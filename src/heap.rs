use std::cmp::Ordering;
use std::fmt;
use std::mem::replace;

pub struct MinHeap<K, V>
where
    K: Ord,
{
    data: Vec<(K, V)>,
}

impl<K, V> fmt::Debug for MinHeap<K, V>
where
    K: Ord + fmt::Debug,
    V: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MinHeap").field("data", &self.data).finish()
    }
}

impl<K, V> MinHeap<K, V>
where
    K: Ord,
{
    pub fn new() -> Self {
        MinHeap { data: vec![] }
    }

    pub fn with_capacity(capacity: usize) -> Self {
        MinHeap {
            data: Vec::with_capacity(capacity),
        }
    }

    pub fn clear(&mut self) {
        self.data.clear();
    }

    pub fn push(&mut self, priority: K, value: V) {
        self.data.push((priority, value));
        self.bubble_up();
    }

    pub fn peek(&self) -> Option<&V> {
        self.data.first().map(|(_, value)| value)
    }

    pub fn pop(&mut self) -> Option<V> {
        self.pop_priority().map(|(_, value)| value)
    }

    pub fn pop_priority(&mut self) -> Option<(K, V)> {
        if self.data.is_empty() {
            return None;
        }
        let n = self.data.len();
        self.data.swap(0, n - 1);
        let ret = self.data.pop();
        self.push_down();
        ret
    }

    pub fn replace(&mut self, priority: K, value: V) -> Option<V> {
        if self.data.is_empty() {
            return None;
        }
        let (_, ret) = replace(&mut self.data[0], (priority, value));
        self.push_down();
        Some(ret)
    }

    fn bubble_up(&mut self) {
        // bubble up last element to preserve heap structure
        // indexing: parent of n is (n-1)/2
        let mut n = self.data.len() - 1; // index to bubble up
        while n >= 1 && self.data[(n - 1) / 2].0.cmp(&self.data[n].0) == Ordering::Greater {
            let n_parent = (n - 1) >> 1;
            self.data.swap(n, n_parent);
            n = n_parent;
        }
    }

    fn push_down(&mut self) {
        // push down first element to preserve heap structure
        // indexing: children of n are 2n+1, 2n+2
        let mut n = 0;
        while 2 * n + 1 < self.data.len() {
            let mut n_child = 2 * n + 1;

            // select smaller child
            if n_child + 1 < self.data.len()
                && self.data[n_child].0.cmp(&self.data[n_child + 1].0) == Ordering::Greater
            {
                n_child += 1;
            }

            if self.data[n].0.cmp(&self.data[n_child].0) != Ordering::Greater {
                break;
            }

            self.data.swap(n, n_child);
            n = n_child;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entries(keys: &[i32]) -> Vec<(i32, i32)> {
        keys.iter().map(|&k| (k, -k)).collect()
    }

    #[test]
    fn test_bubble_up() {
        let mut heap = MinHeap {
            data: entries(&[0, 1, 2, 3, 4, 5, 6, 7]),
        };

        heap.push(-1, 1);
        assert_eq!(heap.data, entries(&[-1, 0, 2, 1, 4, 5, 6, 7, 3]));

        heap.push(-2, 2);
        assert_eq!(heap.data, entries(&[-2, -1, 2, 1, 0, 5, 6, 7, 3, 4]));

        heap.push(-3, 3);
        assert_eq!(heap.data, entries(&[-3, -2, 2, 1, -1, 5, 6, 7, 3, 4, 0]));

        heap.push(-4, 4);
        assert_eq!(
            heap.data,
            entries(&[-4, -2, -3, 1, -1, 2, 6, 7, 3, 4, 0, 5])
        );
    }

    #[test]
    fn test_push_down() {
        let mut heap = MinHeap {
            data: entries(&[0, 1, 2, 3, 4, 5, 6, 7]),
        };

        heap.data[0] = (8, -8);
        heap.push_down();
        assert_eq!(heap.data, entries(&[1, 3, 2, 7, 4, 5, 6, 8]));

        heap.data[0] = (9, -9);
        heap.push_down();
        assert_eq!(heap.data, entries(&[2, 3, 5, 7, 4, 9, 6, 8]));

        heap.data[0] = (10, -10);
        heap.push_down();
        assert_eq!(heap.data, entries(&[3, 4, 5, 7, 10, 9, 6, 8]));

        for k in 11..=14 {
            heap.push(k, -k);
        }

        heap.data[0] = (15, -15);
        heap.push_down();
        assert_eq!(
            heap.data,
            entries(&[4, 7, 5, 8, 10, 9, 6, 15, 11, 12, 13, 14])
        );

        heap.data[0] = (16, -16);
        heap.push_down();
        assert_eq!(
            heap.data,
            entries(&[5, 7, 6, 8, 10, 9, 16, 15, 11, 12, 13, 14])
        );

        heap.data[0] = (17, -17);
        heap.push_down();
        assert_eq!(
            heap.data,
            entries(&[6, 7, 9, 8, 10, 14, 16, 15, 11, 12, 13, 17])
        );
    }

    #[test]
    fn test_heap() {
        let mut heap = MinHeap::with_capacity(3);
        assert_eq!(heap.pop(), None);

        for k in [5, 3, 4, 1, 2] {
            heap.push(k, -k);
        }

        for k in 1..=5 {
            assert_eq!(heap.peek(), Some(&-k));
            assert_eq!(heap.pop(), Some(-k));
        }
        assert_eq!(heap.peek(), None);
        assert_eq!(heap.pop(), None);
    }

    #[test]
    fn test_replace() {
        let mut heap = MinHeap::new();
        assert_eq!(heap.replace(0, String::from("unused")), None);
        assert_eq!(heap.peek(), None);

        heap.push(2, String::from("second"));
        heap.push(1, String::from("first"));
        assert_eq!(
            heap.replace(0, String::from("zero")).as_deref(),
            Some("first")
        );
        assert_eq!(heap.peek().map(String::as_str), Some("zero"));
        assert_eq!(
            heap.replace(3, String::from("third")).as_deref(),
            Some("zero")
        );
        assert_eq!(heap.pop().as_deref(), Some("second"));
        assert_eq!(heap.pop().as_deref(), Some("third"));
        assert_eq!(heap.pop(), None);
    }

    #[test]
    fn test_equal_priorities() {
        #[derive(Debug, PartialEq)]
        struct Value(i32);

        let mut heap = MinHeap::new();
        heap.push(1, Value(2));
        heap.push(1, Value(1));
        let mut values = [heap.pop().unwrap().0, heap.pop().unwrap().0];
        values.sort();
        assert_eq!(values, [1, 2]);
    }
}
