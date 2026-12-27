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
