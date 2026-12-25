use crate::Array;

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn fill_random_slice(&mut self, random_vec: &mut [u64]) {
        random_vec.fill_with(|| self.next_u64());
    }
}

pub struct Sorted;
pub struct Reverse;
pub struct Random {
    rng: Rng,
}

impl Random {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: Rng::new(seed),
        }
    }
}

impl Array for Sorted {
    fn name(&self) -> &'static str {
        "sorted"
    }

    fn init(&mut self, a: &mut [u64]) {
        for (i, val) in a.iter_mut().enumerate() {
            *val = i as u64;
        }
    }
}

impl Array for Reverse {
    fn name(&self) -> &'static str {
        "reverse"
    }

    fn init(&mut self, a: &mut [u64]) {
        for i in 0..a.len() {
            a[i] = (a.len() - i) as u64;
        }
    }
}

impl Array for Random {
    fn name(&self) -> &'static str {
        "random"
    }

    fn init(&mut self, a: &mut [u64]) {
        self.rng.fill_random_slice(a);
    }
}
