use std::borrow::Borrow;
use std::f64;
use std::hash::{BuildHasher, Hash, RandomState};
use std::marker::PhantomData;

pub struct BloomFilter<T> {
    num_of_bits: usize,
    num_of_hashes: usize,
    bitset: Vec<u64>,
    state1: RandomState,
    state2: RandomState,
    _marker: PhantomData<T>,
}

impl<T> BloomFilter<T> {
    /// Constructs a ``BloomFilter`` with `expected_elements` and `false_positive_rate`
    ///
    /// # Panics
    ///
    /// Panics if `expected_elements <= 0` or `false_positive_rate <= 0.0` or
    /// `false_positive_rate >= 1.0`
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    #[must_use]
    pub fn new(expected_elements: usize, false_positive_rate: f64) -> Self {
        assert!(expected_elements > 0, "expected_elements must be > 0");
        assert!(
            false_positive_rate > 0.0 && false_positive_rate < 1.0,
            "false_positive_rate must be in (0.0, 1.0)"
        );

        let num_of_bits = f64::ceil(
            -(expected_elements as f64 * f64::ln(false_positive_rate))
                / (f64::consts::LN_2.powi(2)),
        ) as usize;

        let num_of_hashes =
            f64::ceil((num_of_bits as f64 / expected_elements as f64) * f64::consts::LN_2) as usize;

        let num_of_u64 = num_of_bits.div_ceil(64);

        Self {
            num_of_bits,
            num_of_hashes,
            bitset: vec![0; num_of_u64],
            state1: RandomState::new(),
            state2: RandomState::new(),
            _marker: PhantomData::<T>,
        }
    }

    #[allow(clippy::cast_possible_truncation)]
    fn bitset_coords(&self, hash1: u64, hash2: u64, i: usize) -> (usize, u64) {
        let combined =
            hash1.wrapping_add((i as u64).wrapping_mul(hash2)) % (self.num_of_bits as u64);
        (combined as usize / 64, 1_u64 << (combined % 64))
    }

    pub fn insert<Q>(&mut self, item: &Q)
    where
        T: Borrow<Q>,
        Q: Hash + ?Sized,
    {
        let hash1 = self.state1.hash_one(item);
        let hash2 = self.state2.hash_one(item);

        for i in 0..self.num_of_hashes {
            let (word, mask) = self.bitset_coords(hash1, hash2, i);

            self.bitset[word] |= mask;
        }
    }

    #[must_use]
    pub fn contains<Q>(&self, item: &Q) -> bool
    where
        T: Borrow<Q>,
        Q: Hash + ?Sized,
    {
        let hash1 = self.state1.hash_one(item);
        let hash2 = self.state2.hash_one(item);

        for i in 0..self.num_of_hashes {
            let (word, mask) = self.bitset_coords(hash1, hash2, i);

            if self.bitset[word] & mask == 0 {
                return false;
            }
        }

        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn optimal_sizing_parameters() {
        let filter = BloomFilter::<String>::new(1_000_000, 0.01);
        assert_eq!(filter.num_of_bits, 9_585_059);
        assert_eq!(filter.num_of_hashes, 7);
        assert_eq!(filter.bitset.len(), 9_585_059_usize.div_ceil(64));
    }

    #[test]
    fn string_filter_with_borrowed_str_and_no_false_negatives() {
        let mut filter = BloomFilter::<String>::new(1_000, 0.001);

        filter.insert("jotaro");
        filter.insert("josuke");
        assert!(filter.contains("jotaro"));
        assert!(filter.contains("josuke"));
        assert!(!filter.contains("dio"));

        for i in 0..1_000 {
            let s = format!("key_{i}");
            filter.insert(&s);
        }
        for i in 0..1_000 {
            let s = format!("key_{i}");
            assert!(filter.contains(s.as_str()), "false negative on {s}");
        }
    }

    #[test]
    fn empirical_false_positive_rate_within_bounds() {
        let n = 10_000_u64;
        let target_fp = 0.01;
        let mut filter = BloomFilter::<u64>::new(usize::try_from(n).unwrap(), target_fp);

        for x in 0..n {
            filter.insert(&x);
        }
        for x in 0..n {
            assert!(filter.contains(&x));
        }

        let trials = 50_000_u64;
        let false_positives = (n..n + trials).filter(|x| filter.contains(x)).count();
        // Expected ~500 (1%); allow up to 2.5% (1250) so random SipHash keys never flake
        assert!(
            false_positives < 1_250,
            "false positive rate too high: {false_positives}/{trials}"
        );
    }

    #[test]
    #[should_panic(expected = "expected_elements must be > 0")]
    fn zero_elements_panics() {
        let _ = BloomFilter::<u64>::new(0, 0.01);
    }

    #[test]
    #[should_panic(expected = "false_positive_rate must be in (0.0, 1.0)")]
    fn zero_fp_rate_panics() {
        let _ = BloomFilter::<u64>::new(100, 0.0);
    }

    #[test]
    #[should_panic(expected = "false_positive_rate must be in (0.0, 1.0)")]
    fn one_fp_rate_panics() {
        let _ = BloomFilter::<u64>::new(100, 1.0);
    }
}
