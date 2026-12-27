pub trait PrefixFenwickTree {
    type Value: Copy;
    fn identity() -> Self::Value;
    fn op(a: Self::Value, b: Self::Value) -> Self::Value;
}

pub trait RangeFenwickTree: PrefixFenwickTree {
    fn inv_op(a: Self::Value, b: Self::Value) -> Self::Value;
}
pub struct FenwickTree<P: PrefixFenwickTree> {
    tree: Vec<P::Value>,
}

impl<P: PrefixFenwickTree> FenwickTree<P> {
    #[must_use]
    pub fn new(n: usize) -> Self {
        Self {
            tree: vec![P::identity(); n + 1],
        }
    }

    /// Applies `delta` at 1-indexed position `i`.
    ///
    /// # Panics
    ///
    /// Panics if `i == 0` or `i > n`.
    pub fn update(&mut self, mut i: usize, delta: P::Value) {
        let n = self.tree.len() - 1;

        assert!(i > 0 && i <= n, "i out of (0,n] range");

        while i <= n {
            self.tree[i] = P::op(self.tree[i], delta);
            i += i.isolate_lowest_one();
        }
    }

    /// Returns the combined prefix value over `1..=i` (or `identity()` if `i == 0`).
    ///
    /// # Panics
    ///
    /// Panics if `i > n`.
    #[must_use]
    pub fn query_prefix(&self, mut i: usize) -> P::Value {
        assert!(i < self.tree.len(), "i greater than n");
        let mut res = P::identity();
        while i > 0 {
            res = P::op(res, self.tree[i]);
            i -= i.isolate_lowest_one();
        }
        res
    }
}

impl<R: RangeFenwickTree> FenwickTree<R> {
    /// Returns the combined value over the 1-indexed inclusive range `left..=right`.
    ///
    /// # Panics
    ///
    /// Panics if `left == 0`, `left > right`, or `right > n`.
    #[must_use]
    pub fn query_range(&self, left: usize, right: usize) -> R::Value {
        assert!(
            0 < left && left <= right && right < self.tree.len(),
            "invalid range [{left}, {right}]"
        );
        R::inv_op(self.query_prefix(right), self.query_prefix(left - 1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Sum;
    impl PrefixFenwickTree for Sum {
        type Value = i64;
        fn identity() -> Self::Value {
            0
        }
        fn op(a: Self::Value, b: Self::Value) -> Self::Value {
            a + b
        }
    }
    impl RangeFenwickTree for Sum {
        fn inv_op(a: Self::Value, b: Self::Value) -> Self::Value {
            a - b
        }
    }

    struct Max;
    impl PrefixFenwickTree for Max {
        type Value = i64;
        fn identity() -> Self::Value {
            i64::MIN
        }
        fn op(a: Self::Value, b: Self::Value) -> Self::Value {
            a.max(b)
        }
    }

    struct Xor;
    impl PrefixFenwickTree for Xor {
        type Value = u64;
        fn identity() -> Self::Value {
            0
        }
        fn op(a: Self::Value, b: Self::Value) -> Self::Value {
            a ^ b
        }
    }
    impl RangeFenwickTree for Xor {
        fn inv_op(a: Self::Value, b: Self::Value) -> Self::Value {
            a ^ b
        }
    }

    #[test]
    fn sum_tree_basic_and_negative_deltas() {
        let mut ft = FenwickTree::<Sum>::new(10);

        assert_eq!(ft.query_prefix(0), 0);
        assert_eq!(ft.query_range(1, 10), 0);

        ft.update(3, 5);
        ft.update(5, 2);
        ft.update(1, 10);
        ft.update(10, -4);

        assert_eq!(ft.query_prefix(0), 0);
        assert_eq!(ft.query_prefix(1), 10);
        assert_eq!(ft.query_range(1, 1), 10);
        assert_eq!(ft.query_range(2, 5), 7);
        assert_eq!(ft.query_range(1, 10), 13);

        // Multiple updates on same index including negative delta
        ft.update(3, -8);
        assert_eq!(ft.query_range(3, 3), -3);
        assert_eq!(ft.query_range(2, 5), -1);
    }

    #[test]
    fn max_tree_prefixes() {
        let mut ft = FenwickTree::<Max>::new(10);
        assert_eq!(ft.query_prefix(0), i64::MIN);
        assert_eq!(ft.query_prefix(10), i64::MIN);

        ft.update(2, 10);
        ft.update(4, 25);
        ft.update(7, 15);
        ft.update(4, 5); // smaller value shouldn't decrease max

        assert_eq!(ft.query_prefix(1), i64::MIN);
        assert_eq!(ft.query_prefix(2), 10);
        assert_eq!(ft.query_prefix(3), 10);
        assert_eq!(ft.query_prefix(4), 25);
        assert_eq!(ft.query_prefix(5), 25);
        assert_eq!(ft.query_prefix(10), 25);

        ft.update(10, 100);
        assert_eq!(ft.query_prefix(9), 25);
        assert_eq!(ft.query_prefix(10), 100);
    }

    #[test]
    fn xor_tree_and_self_inverse() {
        let mut ft = FenwickTree::<Xor>::new(8);

        ft.update(1, 0b0100);
        ft.update(2, 0b0111);
        ft.update(5, 0b1010);
        ft.update(8, 0b1111);

        assert_eq!(ft.query_range(1, 2), 0b0011);
        assert_eq!(ft.query_range(2, 5), 0b0111 ^ 0b1010);
        assert_eq!(ft.query_range(1, 8), 0b0100 ^ 0b0111 ^ 0b1010 ^ 0b1111);

        // XORing same value again cancels it out
        ft.update(2, 0b0111);
        assert_eq!(ft.query_range(1, 2), 0b0100);
    }

    #[test]
    fn sum_matches_brute_force() {
        let n = 32;
        let mut ft = FenwickTree::<Sum>::new(n);
        let mut naive = vec![0_i64; n + 1];

        let mut state = 123_456_789_u64;
        let mut next_u64 = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };

        for _ in 0..100 {
            let idx = usize::try_from(next_u64() % n as u64).unwrap() + 1;
            let delta = i64::try_from(next_u64() % 2001).unwrap() - 1000;
            ft.update(idx, delta);
            naive[idx] += delta;

            for l in 1..=n {
                let mut acc = 0;
                for (r, &val) in naive.iter().enumerate().skip(l) {
                    acc += val;
                    assert_eq!(ft.query_range(l, r), acc, "mismatch on [{l}, {r}]");
                }
            }
        }
    }

    #[test]
    #[should_panic(expected = "i out of (0,n] range")]
    fn update_zero_panics() {
        let mut ft = FenwickTree::<Sum>::new(5);
        ft.update(0, 1);
    }

    #[test]
    #[should_panic(expected = "i out of (0,n] range")]
    fn update_out_of_bounds_panics() {
        let mut ft = FenwickTree::<Sum>::new(5);
        ft.update(6, 1);
    }

    #[test]
    #[should_panic(expected = "i greater than n")]
    fn query_prefix_out_of_bounds_panics() {
        let ft = FenwickTree::<Sum>::new(5);
        let _ = ft.query_prefix(6);
    }

    #[test]
    #[should_panic(expected = "invalid range")]
    fn query_range_inverted_panics() {
        let ft = FenwickTree::<Sum>::new(5);
        let _ = ft.query_range(4, 2);
    }

    #[test]
    #[should_panic(expected = "invalid range")]
    fn query_range_zero_left_panics() {
        let ft = FenwickTree::<Sum>::new(5);
        let _ = ft.query_range(0, 3);
    }
}
