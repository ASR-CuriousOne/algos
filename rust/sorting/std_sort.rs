use crate::Sorter;

pub struct StdSort;
pub struct StdSortUnstable;

impl Sorter for StdSort {
    fn name(&self) -> &'static str {
        "std_sort"
    }

    #[expect(clippy::stable_sort_primitive)]
    fn sort(&self, a: &mut [u64]) {
        a.sort();
    }
}

impl Sorter for StdSortUnstable {
    fn name(&self) -> &'static str {
        "std_sort_unstable"
    }

    fn sort(&self, a: &mut [u64]) {
        a.sort_unstable();
    }
}
