use std::mem::swap;

pub struct DS {
    component_count: usize,
    roots: Vec<usize>,
    sizes: Vec<usize>,
}

impl DS {
    #[must_use]
    pub fn new(n: usize) -> Self {
        Self {
            component_count: n,
            roots: (0..=n).collect(),
            sizes: vec![1; n + 1],
        }
    }

    pub fn find(&mut self, x: usize) -> usize {
        if self.roots[x] == x {
            return x;
        }
        let root = self.find(self.roots[x]);
        self.roots[x] = root;
        root
    }

    pub fn unite(&mut self, x: usize, y: usize) -> bool {
        let (mut r1, mut r2) = (self.find(x), self.find(y));
        if r1 == r2 {
            false
        } else {
            if self.sizes[r1] < self.sizes[r2] {
                swap(&mut r1, &mut r2);
            }

            self.roots[r2] = r1;
            self.sizes[r1] += self.sizes[r2];
            self.component_count -= 1;

            true
        }
    }

    pub fn is_connected(&mut self, x: usize, y: usize) -> bool {
        self.find(x) == self.find(y)
    }

    #[must_use]
    pub fn size(&mut self, x: usize) -> usize {
        let root = self.find(x);
        self.sizes[root]
    }

    #[must_use]
    pub fn component_count(&self) -> usize {
        self.component_count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_state() {
        let mut ds = DS::new(5);
        assert_eq!(ds.component_count(), 5);
        for i in 1..=5 {
            assert_eq!(ds.size(i), 1);
            assert!(ds.is_connected(i, i));
        }
        assert!(!ds.is_connected(1, 2));
    }

    #[test]
    fn unite_and_connectivity() {
        let mut ds = DS::new(5);

        assert!(ds.unite(1, 2));
        assert!(!ds.unite(1, 2)); // already connected
        assert!(ds.is_connected(1, 2));
        assert_eq!(ds.component_count(), 4);
        assert_eq!(ds.size(1), 2);
        assert_eq!(ds.size(2), 2);

        assert!(ds.unite(2, 3));
        assert!(ds.is_connected(1, 3));
        assert_eq!(ds.component_count(), 3);
        assert_eq!(ds.size(3), 3);
    }

    #[test]
    fn merge_components_and_path_compression() {
        let mut ds = DS::new(6);
        assert!(ds.unite(1, 2));
        assert!(ds.unite(3, 4));
        assert!(ds.unite(5, 6));
        assert_eq!(ds.component_count(), 3);

        assert!(ds.unite(2, 4));
        assert!(ds.unite(4, 6));
        assert_eq!(ds.component_count(), 1);

        let root = ds.find(1);
        for i in 1..=6 {
            assert_eq!(ds.find(i), root);
            assert_eq!(ds.size(i), 6);
        }
    }
}
