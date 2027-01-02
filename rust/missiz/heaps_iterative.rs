use std::{
    error::Error,
    io::{self, BufWriter, Read, Write},
};

struct Permutations<T> {
    a: Vec<T>,
    c: Vec<usize>,
    i: usize,
}

impl<T> Permutations<T>
where
    T: Clone,
{
    fn new(a: Vec<T>) -> Self {
        let n = a.len();
        Self {
            a,
            c: vec![0; n],
            i: 0,
        }
    }

    fn next_perm(&mut self) -> Option<&[T]> {
        if self.i == 0 {
            self.i = 1;
            return Some(&self.a);
        }

        let n = self.a.len();

        while self.i < n {
            if self.c[self.i] < self.i {
                if self.i.is_multiple_of(2) {
                    self.a.swap(0, self.i);
                } else {
                    self.a.swap(self.c[self.i], self.i);
                }
                self.c[self.i] += 1;
                self.i = 1;
                return Some(&self.a);
            }
            self.c[self.i] = 0;
            self.i += 1;
        }

        None
    }
}

impl<T> Iterator for Permutations<T>
where
    T: Clone,
{
    type Item = Vec<T>;

    fn next(&mut self) -> Option<Self::Item> {
        self.next_perm().map(<[T]>::to_vec)
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;

    let mut it = input.split_whitespace();

    macro_rules! next {
        ($t:ty) => {
            it.next().unwrap().parse::<$t>().unwrap()
        };
        ($t: ty, $n: expr) => {
            (0..$n).map(|_| next!($t)).collect::<Vec<_>>()
        };
        ($($t:ty), +) => {
            ($(next!($t)), + )
        }
    }

    let n = next!(usize);

    let a = next!(usize, n);

    let mut out = BufWriter::new(io::stdout().lock());

    let mut perms = Permutations::new(a.clone());

    while let Some(perm) = perms.next_perm() {
        writeln!(out, "{perm:?}")?;
    }

    let perms = Permutations::new(a);

    let all_perms = perms.collect::<Vec<_>>();
    writeln!(out, "{all_perms:?}")?;

    Ok(())
}
