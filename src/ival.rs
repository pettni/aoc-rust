#[derive(Debug, PartialEq, Eq, Clone, Copy, PartialOrd, Ord)]
pub struct Ival {
    pub lo: i64,
    pub hi: i64,
}

impl Ival {
    pub fn new(lo: i64, hi: i64) -> Self {
        Self { lo, hi }
    }

    pub fn singleton(val: i64) -> Self {
        Self { lo: val, hi: val }
    }

    pub fn len(&self) -> i64 {
        std::cmp::max(0, self.hi - self.lo + 1)
    }

    pub fn is_empty(&self) -> bool {
        self.hi < self.lo
    }

    pub fn contains(&self, x: i64) -> bool {
        self.lo <= x && x <= self.hi
    }

    pub fn overlap(&self, other: &Ival) -> bool {
        std::cmp::max(self.lo, other.lo) <= std::cmp::min(self.hi, other.hi)
    }

    pub fn intersect(&self, other: &Ival) -> Ival {
        Ival {
            lo: std::cmp::max(self.lo, other.lo),
            hi: std::cmp::min(self.hi, other.hi),
        }
    }

    pub fn can_merge(&self, other: &Ival) -> bool {
        self.overlap(other) || self.hi + 1 == other.lo || other.hi + 1 == self.lo
    }

    pub fn merge(&self, other: &Ival) -> Ival {
        if !self.can_merge(other) {
            unreachable!("Tried to merge non-overlapping interval");
        }

        Ival {
            lo: std::cmp::min(self.lo, other.lo),
            hi: std::cmp::max(self.hi, other.hi),
        }
    }
}

impl Default for Ival {
    fn default() -> Self {
        Ival { lo: 0, hi: 0 }
    }
}

pub fn merge_ivals(ivals: &mut Vec<Ival>) {
    ivals.sort();

    let dummy_ival = Ival { lo: 0, hi: -1 };

    let mut i = 0;
    while i + 1 < ivals.len() {
        if ivals[i].can_merge(&ivals[i + 1]) {
            ivals[i + 1] = ivals[i].merge(&ivals[i + 1]);
            ivals[i] = dummy_ival;
        }
        i += 1;
    }
    ivals.retain(|x| !x.is_empty());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_merge1() {
        let mut ivals = vec![
            Ival { lo: 0, hi: 5 },
            Ival { lo: 7, hi: 14 },
            Ival { lo: 15, hi: 32 },
            Ival { lo: 3, hi: 8 },
        ];

        merge_ivals(&mut ivals);

        assert_eq!(ivals, vec![Ival { lo: 0, hi: 32 }])
    }

    #[test]
    fn test_merge2() {
        let mut ivals = vec![
            Ival { lo: 0, hi: 5 },
            Ival { lo: 15, hi: 32 },
            Ival { lo: 3, hi: 8 },
        ];

        merge_ivals(&mut ivals);

        assert_eq!(ivals, vec![Ival { lo: 0, hi: 8 }, Ival { lo: 15, hi: 32 }])
    }
}
