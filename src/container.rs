use std::{
    hash::{Hash, Hasher},
    ops::Index,
};

#[derive(Clone, Debug)]
pub struct StaticVec<T, const CAPACITY: usize> {
    data: [T; CAPACITY],
    ptr: usize,
}

impl<T: Copy + Default, const CAPACITY: usize> StaticVec<T, CAPACITY> {
    pub fn new() -> Self {
        StaticVec {
            data: [T::default(); CAPACITY],
            ptr: 0,
        }
    }

    pub fn from_iter(ts: impl Iterator<Item = T>) -> Self {
        let mut ret = Self::new();
        for t in ts {
            ret.push(t);
        }
        ret
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn len(&self) -> usize {
        self.ptr
    }

    pub fn push(&mut self, element: T) {
        if self.ptr >= CAPACITY {
            panic!("Out of stack");
        }
        self.data[self.ptr] = element;
        self.ptr += 1;
    }

    pub fn pop_back(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }
        let ret = self.data[self.ptr - 1];
        self.ptr -= 1;
        Some(ret)
    }

    pub fn get(&self, i: usize) -> Option<&T> {
        if i >= self.ptr {
            return None;
        }
        Some(&self.data[i])
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.data.iter().take(self.ptr)
    }

    pub fn get_mut(&mut self, i: usize) -> Option<&mut T> {
        if i >= self.ptr {
            return None;
        }
        Some(&mut self.data[i])
    }

    pub fn last(&mut self) -> Option<&T> {
        if self.is_empty() {
            return None;
        }
        Some(&self.data[self.ptr - 1])
    }
}

impl<T: Copy + Default + PartialEq, const N: usize> PartialEq for StaticVec<T, N> {
    fn eq(&self, other: &Self) -> bool {
        self.iter().zip(other.iter()).all(|(a, b)| *a == *b)
    }
}

impl<T: Copy + Default + PartialEq, const N: usize> Eq for StaticVec<T, N> {}

impl<T: Copy + Default, const CAPACITY: usize> Default for StaticVec<T, CAPACITY> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Copy + Default, const CAPACITY: usize> FromIterator<T> for StaticVec<T, CAPACITY> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut ret: StaticVec<T, CAPACITY> = StaticVec::new();
        for t in iter.into_iter() {
            ret.push(t);
        }
        ret
    }
}

impl<T: Copy + Default, const CAPACITY: usize> IntoIterator for StaticVec<T, CAPACITY> {
    type Item = T;
    type IntoIter = std::iter::Take<std::array::IntoIter<T, CAPACITY>>;

    fn into_iter(self) -> Self::IntoIter {
        self.data.into_iter().take(self.ptr)
    }
}

/// Index with Vec2i = (x, y).
impl<T, const CAPACITY: usize> Index<usize> for StaticVec<T, CAPACITY> {
    type Output = T;
    fn index(&self, i: usize) -> &Self::Output {
        &self.data[i]
    }
}

impl<T: Default + Copy + Hash, const CAPACITY: usize> Hash for StaticVec<T, CAPACITY> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.data[..self.ptr].hash(state)
    }
}

/// Implementation of the Priority Queue concept for the special case of integer-valued
/// costs with bounded increases.
///
/// https://en.wikipedia.org/wiki/Bucket_queue
pub struct BucketQueue<T> {
    buckets: Vec<Vec<T>>,
    priority: u64,
}

impl<T> BucketQueue<T> {
    /// Create a new BucketQueue.
    ///
    /// The number of buckets num_buckets bounds the largest
    /// priority increment between current node and newly inserted node.
    ///
    /// In particular, a bucket queue with N buckets allows cost increments in [0, N-1).
    pub fn new(num_buckets: usize) -> Self
    where
        T: Clone,
    {
        let mut buckets: Vec<Vec<T>> = vec![];
        buckets.resize(num_buckets, vec![]);
        BucketQueue {
            buckets,
            priority: 0,
        }
    }

    /// Check if queue is empty.
    pub fn is_empty(&self) -> bool {
        self.buckets.iter().all(|x| x.is_empty())
    }

    /// Return length of bucket.
    pub fn len(&self) -> usize {
        self.buckets.iter().map(|x| x.len()).sum()
    }

    /// Remove all elements and reset priority counter to 0.
    pub fn reset(&mut self) {
        for bucket in self.buckets.iter_mut() {
            bucket.clear();
        }
        self.priority = 0;
    }

    /// Push a new priority-val pair to the queue.
    ///
    /// The priority must be s.t. internal_priority <= priority < internal_priority + n,
    /// where n is the number of buckets.
    pub fn push(&mut self, priority: u64, val: T) {
        assert!(self.priority <= priority);
        assert!(priority < self.priority + self.buckets.len() as u64);
        let bucket_id = priority as usize % self.buckets.len();
        self.buckets[bucket_id].push(val);
    }

    /// Return and return an element with the lowest priority.
    ///
    /// Returns (priority, element) if an element is found.
    ///
    /// Increments the internal priority counter until an element is found.
    /// Future elements must have a priority at least as large as the most
    /// recently returned priority.
    pub fn pop(&mut self) -> Option<(u64, T)> {
        for _ in 0..self.buckets.len() {
            if !self.buckets[self.priority as usize % self.buckets.len()].is_empty() {
                break;
            }
            self.priority += 1;
        }
        let bucket_id = self.priority as usize % self.buckets.len();
        self.buckets[bucket_id].pop().map(|x| (self.priority, x))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stack() {
        let mut stack = StaticVec::<u32, 32>::new();
        assert!(stack.is_empty());
        assert_eq!(stack.pop_back(), None);
        stack.push(1);
        stack.push(2);
        stack.push(3);
        assert_eq!(stack.len(), 3);
        assert_eq!(stack.pop_back(), Some(3));
        assert_eq!(stack.pop_back(), Some(2));
        assert_eq!(stack.pop_back(), Some(1));
    }

    #[test]
    fn test_bucket_queue() {
        let mut queue = BucketQueue::<()>::new(5);
        queue.push(1, ());
        queue.push(2, ());
        queue.push(0, ());

        assert_eq!(queue.len(), 3);

        let (cur_prio, _) = queue.pop().unwrap();
        assert_eq!(cur_prio, 0);
        assert_eq!(queue.priority, 0);

        let (cur_prio, _) = queue.pop().unwrap();
        assert_eq!(cur_prio, 1);
        assert_eq!(queue.priority, 1);

        queue.push(4, ());

        let (cur_prio, _) = queue.pop().unwrap();
        assert_eq!(cur_prio, 2);
        assert_eq!(queue.priority, 2);

        queue.push(5, ());

        let (cur_prio, _) = queue.pop().unwrap();
        assert_eq!(cur_prio, 4);
        assert_eq!(queue.priority, 4);

        queue.push(4, ());
        queue.push(8, ());

        let (cur_prio, _) = queue.pop().unwrap();
        assert_eq!(cur_prio, 4);

        let (cur_prio, _) = queue.pop().unwrap();
        assert_eq!(cur_prio, 5);

        let (cur_prio, _) = queue.pop().unwrap();
        assert_eq!(cur_prio, 8);

        assert!(queue.is_empty());
    }
}
