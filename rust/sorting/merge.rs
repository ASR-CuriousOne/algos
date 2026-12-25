use crate::Sorter;

pub struct Merge;

impl Merge {
    fn merge_sort_rec<T>(a: &mut [T], temp: &mut [T])
    where
        T: Ord + Copy,
    {
        let slice_size = a.len();

        if slice_size <= 1 {
            return;
        }

        let mid = slice_size / 2;
        Self::merge_sort_rec(&mut a[..mid], &mut temp[..mid]);
        Self::merge_sort_rec(&mut a[mid..], &mut temp[mid..]);

        let (mut i, mut j) = (0, mid);
        let mut k = 0;
        while i < mid && j < slice_size {
            if a[i] <= a[j] {
                temp[k] = a[i];
                i += 1;
            } else {
                temp[k] = a[j];
                j += 1;
            }

            k += 1;
        }

        if i < mid {
            temp[k..].copy_from_slice(&a[i..mid]);
        } else {
            temp[k..].copy_from_slice(&a[j..slice_size]);
        }

        a.copy_from_slice(temp);
    }

    fn merge_sort<T>(a: &mut [T])
    where
        T: Ord + Copy,
    {
        let mut temp = a.to_vec();
        Self::merge_sort_rec(a, &mut temp);
    }
}

impl Sorter for Merge {
    fn name(&self) -> &'static str {
        "merge_sort"
    }

    fn sort(&self, a: &mut [u64]) {
        Self::merge_sort(a);
    }
}
