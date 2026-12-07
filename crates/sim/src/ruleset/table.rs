//! A value for each key of a fixed list (`Ruleset::defs`, `Ruleset::bases`, the Cults' techs and abilities): an array
//! in the list's order, indexed by key. In files it is a map by key, every key once, so that a data file names what it
//! tunes and a JSON merge patch changes one entry without restating the others.
//!
//! The values are behind a pointer, so that a table, and a ruleset, moved by value costs a pointer's copy however many
//! keys there are: a built-in table's point to its `static` array ([`Table::from_static`]), any other's are on the heap.
//! Changing a built-in table's value first copies its values to the heap.

use std::fmt;
use std::marker::PhantomData;
use std::ops::Index;

use serde::de::{self, MapAccess, Visitor};
use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A key of a [`Table`]: a fieldless enum, whose values in declaration order are its list. The list may leave
/// out the enum's last values, which no table of it holds (`AreaAbility::Scan`, whose numbers aren't in the Cults'
/// table): a file that names one is refused.
pub trait Key: Copy + Ord + fmt::Debug + Serialize + for<'de> Deserialize<'de> + 'static {
    /// Every key, in order: the table's.
    const ALL: &'static [Self];

    /// Its place in [`Key::ALL`]; for a value that isn't one of them, at least the list's length.
    fn index(self) -> usize;
}

/// A value for each key of `K` (module docs), `N` of them.
pub struct Table<K, V: 'static, const N: usize> {
    values: Values<V, N>,
    keys: PhantomData<K>,
}

/// Where a [`Table`]'s values are (module docs).
enum Values<V: 'static, const N: usize> {
    /// A built-in table's: its array, never copied.
    Static(&'static [V; N]),
    /// Every other table's.
    Heap(Box<[V; N]>),
}

impl<K: Key, V, const N: usize> Table<K, V, N> {
    /// The table of `values`, one for each key in [`Key::ALL`]'s order.
    pub fn new(values: [V; N]) -> Self {
        Self::on_heap(Box::new(values))
    }

    /// The table of the values `values` points to, one for each key in [`Key::ALL`]'s order, without copying them: a
    /// built-in table's.
    pub const fn from_static(values: &'static [V; N]) -> Self {
        assert!(K::ALL.len() == N, "a value for each key");
        Self {
            values: Values::Static(values),
            keys: PhantomData,
        }
    }

    /// The table of `value(key)` for each key.
    pub fn from_fn(mut value: impl FnMut(K) -> V) -> Self {
        Self::collected(K::ALL.iter().map(|&key| value(key)).collect())
    }

    /// The table of `values`, one for each key in [`Key::ALL`]'s order, built on the heap: no array of `N` values is
    /// ever on the stack.
    fn collected(values: Vec<V>) -> Self {
        let values = values.into_boxed_slice().try_into();
        Self::on_heap(values.unwrap_or_else(|_| panic!("a value for each key")))
    }

    fn on_heap(values: Box<[V; N]>) -> Self {
        assert!(K::ALL.len() == N, "a value for each key");
        Self {
            values: Values::Heap(values),
            keys: PhantomData,
        }
    }

    /// The values, in the keys' order.
    #[inline]
    fn values(&self) -> &[V; N] {
        match &self.values {
            Values::Static(values) => values,
            Values::Heap(values) => values,
        }
    }

    /// Each key with its value, in the keys' order.
    pub fn iter(&self) -> impl Iterator<Item = (K, &V)> {
        K::ALL.iter().copied().zip(self.values())
    }

    /// The value of `key`, to change: a built-in table's values are copied to the heap first (module docs).
    pub fn get_mut(&mut self, key: K) -> &mut V
    where
        V: Clone,
    {
        if let Values::Static(values) = self.values {
            *self = Self::collected(values.to_vec());
        }
        match &mut self.values {
            Values::Heap(values) => &mut values[key.index()],
            Values::Static(_) => unreachable!("copied to the heap above"),
        }
    }
}

/// A built-in table's clone points to the same values; another's is built on the heap, as [`Table::from_fn`]'s.
impl<K: Key, V: Clone, const N: usize> Clone for Table<K, V, N> {
    fn clone(&self) -> Self {
        match self.values {
            Values::Static(values) => Self::from_static(values),
            Values::Heap(_) => Self::collected(self.values().to_vec()),
        }
    }
}

impl<K: Key, V: PartialEq, const N: usize> PartialEq for Table<K, V, N> {
    fn eq(&self, other: &Self) -> bool {
        self.values() == other.values()
    }
}

impl<K: Key, V: fmt::Debug, const N: usize> fmt::Debug for Table<K, V, N> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_struct("Table")
            .field("values", self.values())
            .field("keys", &self.keys)
            .finish()
    }
}

impl<K: Key, V, const N: usize> Index<K> for Table<K, V, N> {
    type Output = V;

    #[inline]
    fn index(&self, key: K) -> &V {
        &self.values()[key.index()]
    }
}

impl<K: Key, V: Serialize, const N: usize> Serialize for Table<K, V, N> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(N))?;
        for (key, value) in self.iter() {
            map.serialize_entry(&key, value)?;
        }
        map.end()
    }
}

impl<'de, K: Key, V: Deserialize<'de> + 'static, const N: usize> Deserialize<'de> for Table<K, V, N> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Entries<K, V, const N: usize>(PhantomData<(K, V)>);

        impl<'de, K: Key, V: Deserialize<'de> + 'static, const N: usize> Visitor<'de> for Entries<K, V, N> {
            type Value = Table<K, V, N>;

            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                write!(f, "a map with each of the {N} keys once")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut entries: A) -> Result<Self::Value, A::Error> {
                let mut values: Vec<Option<V>> = std::iter::repeat_with(|| None).take(N).collect();
                while let Some(key) = entries.next_key::<K>()? {
                    // A value of the key's type that the table hasn't (`Key::index`).
                    let Some(value) = values.get_mut(key.index()) else {
                        return Err(de::Error::custom(format_args!("{key:?} isn't one of the table's keys")));
                    };
                    if value.replace(entries.next_value()?).is_some() {
                        return Err(de::Error::custom(format_args!("{key:?} appears more than once")));
                    }
                }
                if let Some(missing) = K::ALL.iter().find(|key| values[key.index()].is_none()) {
                    return Err(de::Error::custom(format_args!("{missing:?} is missing")));
                }
                Ok(Table::collected(
                    values
                        .into_iter()
                        .map(|value| value.expect("every key is there"))
                        .collect(),
                ))
            }
        }

        deserializer.deserialize_map(Entries(PhantomData))
    }
}
