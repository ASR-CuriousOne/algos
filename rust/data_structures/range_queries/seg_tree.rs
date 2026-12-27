use super::Monoid;
pub struct SegTree<M: Monoid> {
    tree: Vec<M::Value>,
}

impl<M: Monoid> SegTree<M> {
    #[must_use]
    pub fn new(n: usize) -> Self {
        Self {
            tree: vec![M::identity(); 2 * n],
        }
    }

    pub fn update(&mut self, mut pos: usize, val: M::Value) {
        let n = self.tree.len() / 2;
        pos += n;
        self.tree[pos] = val;

        while pos > 1 {
            self.tree[pos >> 1] = M::op(self.tree[pos & !1], self.tree[pos | 1]);
            pos >>= 1;
        }
    }

    #[must_use]
    pub fn query(&self, mut l: usize, mut r: usize) -> M::Value {
        let n = self.tree.len() / 2;

        l += n;
        r += n + 1;

        let (mut res_left, mut res_right) = (M::identity(), M::identity());

        while l < r {
            if l & 1 != 0 {
                res_left = M::op(res_left, self.tree[l]);
                l += 1;
            }
            if r & 1 != 0 {
                r -= 1;
                res_right = M::op(self.tree[r], res_right);
            }

            l >>= 1;
            r >>= 1;
        }

        M::op(res_left, res_right)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::range_queries::{Max, Sum, Xor};

    #[test]
    fn sum_tree() {
        let mut st = SegTree::<Sum<i64>>::new(10);
        assert_eq!(st.query(0, 9), 0);

        for i in 0..10 {
            st.update(i, i64::try_from(i).unwrap());
        }

        assert_eq!(st.query(0, 0), 0);
        assert_eq!(st.query(1, 3), 6);
        assert_eq!(st.query(0, 9), 45);

        st.update(0, 10);
        st.update(5, -5);

        assert_eq!(st.query(1, 3), 6);
        assert_eq!(st.query(0, 9), 45);
        assert_eq!(st.query(5, 5), -5);
    }

    #[test]
    fn max_tree_with_overwrites_and_negatives() {
        let mut st = SegTree::<Max<i64>>::new(7);
        assert_eq!(st.query(0, 6), None);

        let vals = [-10, -3, -20, -1, -50, -7, -2];
        for (i, &v) in vals.iter().enumerate() {
            st.update(i, Some(v));
        }

        assert_eq!(st.query(0, 6), Some(-1));
        assert_eq!(st.query(0, 2), Some(-3));
        assert_eq!(st.query(4, 6), Some(-2));

        // Overwrite current max with a smaller value
        st.update(3, Some(-100));
        assert_eq!(st.query(0, 6), Some(-2));
        assert_eq!(st.query(0, 4), Some(-3));
    }

    #[test]
    fn xor_tree() {
        let mut st = SegTree::<Xor<u64>>::new(6);
        let vals = [0x03, 0x05, 0x07, 0x0B, 0x0D, 0x11];
        for (i, &v) in vals.iter().enumerate() {
            st.update(i, v);
        }

        assert_eq!(st.query(0, 5), 0x03 ^ 0x05 ^ 0x07 ^ 0x0B ^ 0x0D ^ 0x11);
        assert_eq!(st.query(1, 3), 0x05 ^ 0x07 ^ 0x0B);

        st.update(2, 0);
        assert_eq!(st.query(1, 3), 0x05 ^ 0x0B);
    }

    #[test]
    fn non_commutative_matrix_mul() {
        struct MatMul;
        impl Monoid for MatMul {
            // 2x2 matrix [[a, b], [c, d]]
            type Value = [[i64; 2]; 2];
            fn identity() -> Self::Value {
                [[1, 0], [0, 1]]
            }
            fn op(x: Self::Value, y: Self::Value) -> Self::Value {
                [
                    [x[0][0] * y[0][0] + x[0][1] * y[1][0], x[0][0] * y[0][1] + x[0][1] * y[1][1]],
                    [x[1][0] * y[0][0] + x[1][1] * y[1][0], x[1][0] * y[0][1] + x[1][1] * y[1][1]],
                ]
            }
        }

        let mats = [
            [[1, 2], [3, 4]],
            [[2, 0], [1, 3]],
            [[0, 1], [2, 1]],
            [[3, 1], [0, 2]],
            [[1, 1], [1, 0]],
        ];

        let mut st = SegTree::<MatMul>::new(mats.len());
        for (i, &m) in mats.iter().enumerate() {
            st.update(i, m);
        }

        for l in 0..mats.len() {
            let mut expected = MatMul::identity();
            for (r, &m) in mats.iter().enumerate().skip(l) {
                expected = MatMul::op(expected, m);
                assert_eq!(st.query(l, r), expected, "order mismatch on [{l}, {r}]");
            }
        }
    }

    #[test]
    fn single_element_tree() {
        let mut st = SegTree::<Sum<i64>>::new(1);
        assert_eq!(st.query(0, 0), 0);
        st.update(0, 42);
        assert_eq!(st.query(0, 0), 42);
    }

    #[test]
    fn matches_brute_force_sum_and_max() {
        let n = 37; // non-power-of-two size
        let mut sum_st = SegTree::<Sum<i64>>::new(n);
        let mut max_st = SegTree::<Max<i64>>::new(n);
        let mut naive = vec![0_i64; n];

        for i in 0..n {
            max_st.update(i, Some(0));
        }

        let mut state = 987_654_321_u64;
        let mut next_u64 = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };

        for _ in 0..80 {
            let idx = usize::try_from(next_u64() % n as u64).unwrap();
            let val = i64::try_from(next_u64() % 2001).unwrap() - 1000;
            sum_st.update(idx, val);
            max_st.update(idx, Some(val));
            naive[idx] = val;

            for l in 0..n {
                let mut sum_acc = 0;
                let mut max_acc = i64::MIN;
                for (r, &v) in naive.iter().enumerate().skip(l) {
                    sum_acc += v;
                    max_acc = max_acc.max(v);
                    assert_eq!(sum_st.query(l, r), sum_acc, "sum mismatch on [{l}, {r}]");
                    assert_eq!(max_st.query(l, r), Some(max_acc), "max mismatch on [{l}, {r}]");
                }
            }
        }
    }
}
