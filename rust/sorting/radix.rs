use crate::Sorter;
use std::mem::swap;

pub struct RadixBase10;
pub struct RadixOptimal;

impl Sorter for RadixBase10 {
    fn name(&self) -> &'static str {
        "radix_sort_base_10"
    }

    fn sort(&self, a: &mut [u64]) {
        let Some(&max_val) = a.iter().max() else {
            return;
        };

        let mut output = vec![0; a.len()];

        let mut exp = 1;

        while max_val / exp > 0 {
            let mut count = [0; 10];
            for i in a.iter() {
                count[usize::try_from((i / exp) % 10).unwrap()] += 1;
            }

            for i in 1..count.len() {
                count[i] += count[i - 1];
            }

            for &val in a.iter().rev() {
                let digit = usize::try_from((val / exp) % 10).unwrap();
                count[digit] -= 1;
                output[count[digit]] = val;
            }

            a.copy_from_slice(&output);

            let Some(next) = exp.checked_mul(10) else {
                break;
            };

            exp = next;
        }
    }
}

impl Sorter for RadixOptimal {
    fn name(&self) -> &'static str {
        "radix_optimal"
    }
    fn sort(&self, a: &mut [u64]) {
        const CHUNKS: usize = 8;
        const BASE: usize = 1 << CHUNKS;
        const MASK: u64 = BASE as u64 - 1;
        const SIZE: usize = 64;

        let n = a.len();

        let mut buffer = vec![0; n];

        let mut in_buf = a;
        let mut out_buf: &mut [u64] = &mut buffer;

        for shift in (0..SIZE).step_by(CHUNKS) {
            let mut count = [0; BASE];
            for &val in in_buf.iter() {
                let digit = (val >> shift) & MASK;
                count[digit as usize] += 1;
            }
            let mut sum = 0;
            for i in &mut count {
                let curr = *i;
                *i = sum;
                sum += curr;
            }

            for &val in in_buf.iter() {
                let digit = (val >> shift) & MASK;
                out_buf[count[digit as usize]] = val;
                count[digit as usize] += 1;
            }

            swap(&mut in_buf, &mut out_buf);
        }
    }
}
