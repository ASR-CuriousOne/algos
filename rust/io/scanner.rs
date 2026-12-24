use std::collections::VecDeque;
use std::fmt::Debug;
use std::io::{self, BufRead};
use std::str::FromStr;

struct Scanner<R: BufRead> {
    reader: R,
    buf: VecDeque<String>,
}

impl<R: BufRead> Scanner<R> {
    fn new(reader: R) -> Self {
        Scanner {
            reader,
            buf: VecDeque::<String>::new(),
        }
    }

    fn next<T>(&mut self) -> T
    where
        T: FromStr,
        T::Err: Debug,
    {
        loop {
            if let Some(tok) = self.buf.pop_front() {
                return tok.parse().unwrap();
            }
            let mut input_line = String::new();
            let bytes = self.reader.read_line(&mut input_line).unwrap();
            assert!(bytes > 0, "unexpected EOF");
            self.buf
                .extend(input_line.split_whitespace().map(str::to_owned));
        }
    }
}

fn main() {
    let mut scanner = Scanner::new(io::stdin().lock());
    let n: usize = scanner.next();

    let mut nums: Vec<u64> = Vec::with_capacity(n);

    for _ in 0..n {
        nums.push(scanner.next());
    }

    println!("{n}\n{nums:?}");
}
