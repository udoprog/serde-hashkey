use crate::error::Error;
use crate::float::{FloatPolicy, FloatRepr};
use crate::key::Key;
use ordered_float5 as of5;
use serde::{de, ser};
use std::cmp;
use std::fmt;
use std::hash;

/// An opaque floating-point representation which has a total ordering. This is
/// used by [OrderedFloatPolicy].
#[derive(Clone, Copy)]
pub struct OrderedFloat<T>(pub T);

impl<T> fmt::Debug for OrderedFloat<T>
where
    T: fmt::Debug,
{
    fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, fmt)
    }
}

impl FloatRepr<f32> for OrderedFloat<f32> {
    fn serialize(float: f32) -> Result<Self, Error> {
        Ok(OrderedFloat(float))
    }

    fn visit<'de, V>(&self, visitor: V) -> Result<V::Value, Error>
    where
        V: de::Visitor<'de>,
    {
        visitor.visit_f32(self.0)
    }
}

impl FloatRepr<f64> for OrderedFloat<f64> {
    fn serialize(float: f64) -> Result<Self, Error> {
        Ok(OrderedFloat(float))
    }

    fn visit<'de, V>(&self, visitor: V) -> Result<V::Value, Error>
    where
        V: de::Visitor<'de>,
    {
        visitor.visit_f64(self.0)
    }
}

impl<T> serde::Serialize for OrderedFloat<T>
where
    T: serde::Serialize,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.0.serialize(serializer)
    }
}

macro_rules! impl_total_order {
    ($($ty:ty),*) => {$(
        impl PartialEq for OrderedFloat<$ty> {
            fn eq(&self, other: &Self) -> bool {
                of5::OrderedFloat(self.0) == of5::OrderedFloat(other.0)
            }
        }

        impl Eq for OrderedFloat<$ty> {}

        impl PartialOrd for OrderedFloat<$ty> {
            fn partial_cmp(&self, other: &Self) -> Option<cmp::Ordering> {
                Some(self.cmp(other))
            }
        }

        impl cmp::Ord for OrderedFloat<$ty> {
            fn cmp(&self, other: &Self) -> cmp::Ordering {
                of5::OrderedFloat(self.0).cmp(&of5::OrderedFloat(other.0))
            }
        }

        impl hash::Hash for OrderedFloat<$ty> {
            fn hash<H: hash::Hasher>(&self, state: &mut H) {
                of5::OrderedFloat(self.0).hash(state)
            }
        }
    )*};
}

impl_total_order!(f32, f64);

/// A float serialization policy which delegates decisions to the
/// `ordered-float` crate. This policy is used by the
/// [to_key_with_ordered_float] function.
///
/// [Key]: crate::Key
#[derive(Debug, Clone, Copy, Ord, PartialOrd, Eq, PartialEq, Hash)]
pub struct OrderedFloatPolicy(());

impl FloatPolicy for OrderedFloatPolicy {
    type F32 = OrderedFloat<f32>;
    type F64 = OrderedFloat<f64>;
}

/// Serialize the given value to a [Key] using [OrderedFloatPolicy].
///
/// This policy is derived from the [`OrderedFloat` type] in the
/// [`ordered-float` crate].
///
/// [`OrderedFloat` type]:
///     https://docs.rs/ordered-float/5/ordered_float/struct.OrderedFloat.html
/// [`ordered-float` crate]: https://docs.rs/ordered-float/5/ordered_float/
///
/// # Examples
///
/// ```
/// use serde_derive::{Deserialize, Serialize};
/// use serde_hashkey::{from_key, to_key_with_ordered_float, OrderedFloat, Key};
/// use std::collections::HashMap;
///
/// #[derive(Debug, PartialEq, Serialize, Deserialize)]
/// struct Author {
///     name: String,
///     age: f32,
/// }
///
/// #[derive(Debug, PartialEq, Serialize, Deserialize)]
/// struct Book {
///     title: String,
///     author: Author,
/// }
///
/// # fn main() -> serde_hashkey::Result<()> {
/// let book = Book {
///     title: String::from("Birds of a feather"),
///     author: Author {
///         name: String::from("Noah"),
///         age: 42.5,
///     },
/// };
///
/// let key = to_key_with_ordered_float(&book)?;
/// let book2 = from_key(&key)?;
///
/// assert_eq!(book, book2);
/// # Ok(())
/// # }
/// ```
pub fn to_key_with_ordered_float<T>(value: &T) -> Result<Key<OrderedFloatPolicy>, Error>
where
    T: ser::Serialize,
{
    crate::ser::to_key_with_policy::<T, OrderedFloatPolicy>(value)
}
