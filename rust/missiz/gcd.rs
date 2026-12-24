use std::io::{self, BufWriter, Read, Write};

fn gcd_extended(a: i64, b: i64) -> (i64, i64, i64) {
    if a == 0 {
        return (b, 0, 1);
    }

    let (gcd, x1, y1) = gcd_extended(b % a, a);

    let (x, y) = (y1 - (b / a) * x1, x1);

    (gcd, x, y)
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut it = input.split_whitespace();
    let mut out = BufWriter::new(io::stdout().lock());

    macro_rules! next {
        ($t:ty) => {
            it.next().unwrap().parse::<$t>().unwrap()
        };
    }

    let a = next!(i64);
    let b = next!(i64);

    let (gcd, x, y) = gcd_extended(a, b);

    writeln!(out, "{gcd}").unwrap();
    writeln!(out, "{x} {y}").unwrap();
}
