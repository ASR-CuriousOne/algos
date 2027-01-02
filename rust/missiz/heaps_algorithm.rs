use std::{
    error::Error,
    io::{self, BufWriter, Read, Write},
};

fn heaps_algo<T>(k: usize, a: &mut [T], on_perms: &mut impl FnMut(&[T])) {
    if k <= 1 {
        on_perms(a);
        return;
    }

    heaps_algo(k - 1, a, on_perms);
    for i in 0..k - 1 {
        if k.is_multiple_of(2) {
            a.swap(i, k - 1);
        } else {
            a.swap(0, k - 1);
        }
        heaps_algo(k - 1, a, on_perms);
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
        ($t:ty; $n: expr) => {
            (0..$n).map(|_| next!($t)).collect::<Vec<_>>()
        };

        ($($t:ty), +) => {
            ($(next!($t)), +)
        }
    }

    let n = next!(usize);
    let mut s = next!(usize; n);

    let mut out = BufWriter::new(io::stdout().lock());

    let mut on_perms = |a: &[usize]| writeln!(out, "{a:?}").unwrap();

    heaps_algo(n, &mut s, &mut on_perms);

    Ok(())
}
