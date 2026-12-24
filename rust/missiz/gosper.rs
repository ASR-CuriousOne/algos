use std::io::{self, BufWriter, Read, Write};

fn main() {
    let mut input = String::new();

    io::stdin().read_to_string(&mut input).unwrap();

    let mut it = input.split_whitespace();
    let mut out = BufWriter::new(io::stdout().lock());

    macro_rules! next {
        ($t:ty) => {
            it.next().unwrap().parse::<$t>().unwrap()
        };
        ($t:ty; $n: expr) => {
            (0..$n).map(|_| next!($t)).collect::<Vec<_>>()
        };
        ($($t:ty), +) => {
            ( $(next!($t)), +)
        };

    }

    let (n, k) = next!(u64, u64);

    if k == 0 {
        writeln!(out, "{:08b}", 0usize).unwrap();
        return;
    }

    let (mut mask, limit): (u64, u64) = ((1 << k) - 1, 1 << n);
    while mask < limit {
        writeln!(out, "{mask:08b}").unwrap();

        let c = mask.isolate_lowest_one();
        let r = mask + c;

        mask = (((r ^ mask) >> 2) / c) | r;
    }
}
