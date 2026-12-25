use crate::Sorter;

pub struct Quick;

impl Quick {
    fn quick_sort<T>(a: &mut [T])
    where
        T: Ord,
    {
        let n = a.len();

        if n <= 1 {
            return;
        }

        a.swap(n / 2, n - 1);

        let mut i: usize = 0;
        for j in 0..n - 1 {
            if a[j] < a[n - 1] {
                a.swap(i, j);
                i += 1;
            }
        }

        a.swap(i, n - 1);

        Self::quick_sort(&mut a[..i]);
        Self::quick_sort(&mut a[i + 1..]);
    }
}

impl Sorter for Quick {
    fn name(&self) -> &'static str {
        "quick_sort"
    }

    fn sort(&self, a: &mut [u64]) {
        Self::quick_sort(a);
    }
}
