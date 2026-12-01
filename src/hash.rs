pub use rustc_hash::{FxBuildHasher, FxHashMap, FxHashSet};
use std::cmp::Reverse;
use std::hash::Hash;

pub trait FxHashMapBuilder<K, V> {
    fn new() -> Self;
    fn with_capacity(capacity: usize) -> Self;
    fn build<const N: usize>(array: [(K, V); N]) -> Self;
}

impl<K: Eq + Hash, V> FxHashMapBuilder<K, V> for FxHashMap<K, V> {
    fn new() -> Self {
        Self::with_hasher(FxBuildHasher)
    }

    fn with_capacity(capacity: usize) -> Self {
        Self::with_capacity_and_hasher(capacity, FxBuildHasher)
    }

    fn build<const N: usize>(array: [(K, V); N]) -> Self {
        let mut map = Self::new();
        map.extend(array);
        map
    }
}

pub trait FxHashSetBuilder<K> {
    fn new() -> Self;
    fn with_capacity(capacity: usize) -> Self;
    fn build<const N: usize>(array: [K; N]) -> Self;
}

impl<K: Eq + Hash> FxHashSetBuilder<K> for FxHashSet<K> {
    fn new() -> Self {
        Self::with_hasher(FxBuildHasher)
    }

    fn with_capacity(capacity: usize) -> Self {
        Self::with_capacity_and_hasher(capacity, FxBuildHasher)
    }

    fn build<const N: usize>(array: [K; N]) -> Self {
        let mut map = Self::new();
        map.extend(array);
        map
    }
}

#[derive(Default)]
pub struct FxCounter<T> {
    map: FxHashMap<T, usize>,
}

impl<T: Eq + Hash> FxCounter<T> {
    pub fn new() -> Self {
        Self {
            map: FxHashMap::<T, usize>::new(),
        }
    }

    pub fn add(&mut self, t: T) {
        *self.map.entry(t).or_default() += 1;
    }

    pub fn get(&self, t: &T) -> usize {
        self.map.get(t).copied().unwrap_or(0)
    }

    pub fn counts(&self) -> Vec<(T, usize)>
    where
        T: Clone,
    {
        let mut vals: Vec<(T, usize)> = self
            .map
            .iter()
            .filter(|(_, v)| **v > 0usize)
            .map(|(k, v)| (k.clone(), *v))
            .collect();
        vals.sort_by_key(|(_k, v)| Reverse(*v));
        vals
    }

    pub fn totals(&self) -> usize {
        self.map.values().sum()
    }
}

impl<T: Eq + Hash + Copy> FromIterator<T> for FxCounter<T> {
    fn from_iter<U: IntoIterator<Item = T>>(iter: U) -> Self {
        let mut ret = FxCounter::<T>::new();
        for it in iter.into_iter() {
            ret.add(it);
        }
        ret
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_counter1() {
        let counter = (0..10).collect::<FxCounter<i32>>();

        assert_eq!(counter.get(&-1), 0);
        assert_eq!(counter.get(&0), 1);
        assert_eq!(counter.get(&9), 1);
        assert_eq!(counter.get(&10), 0);

        assert_eq!(counter.totals(), 10);
    }

    #[test]
    fn test_counter2() {
        let test_data = vec![0, 0, 1, 1, 2, 3, 2, 1, 3];
        let counter = test_data
            .iter()
            .map(|x| *x as i32)
            .collect::<FxCounter<i32>>();

        assert_eq!(counter.get(&-1), 0);
        assert_eq!(counter.get(&0), 2);
        assert_eq!(counter.get(&1), 3);
        assert_eq!(counter.get(&2), 2);
        assert_eq!(counter.get(&3), 2);
        assert_eq!(counter.get(&4), 0);

        assert_eq!(*counter.counts().get(0).unwrap(), (1, 3));

        assert_eq!(counter.totals(), 9);
    }
}
