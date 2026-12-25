use crate::Sorter;

pub struct Bubble;

impl Bubble {
    fn bubble_sort<T>(a: &mut [T])
    where
        T: Ord,
    {
        let n = a.len();

        if n <= 1 {
            return;
        }

        for pass in 0..n - 1 {
            let mut is_sorted = true;
            for i in 0..n - 1 - pass {
                if a[i] > a[i + 1] {
                    a.swap(i, i + 1);
                    is_sorted = false;
                }
            }

            if is_sorted {
                break;
            }
        }
    }
}

impl Sorter for Bubble {
    fn name(&self) -> &'static str {
        "bubble_sort"
    }
    fn sort(&self, a: &mut [u64]) {
        Self::bubble_sort(a);
    }
}
