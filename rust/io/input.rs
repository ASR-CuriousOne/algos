use std::fmt::Debug;
use std::io::{self, Read};
use std::str::FromStr;

fn next<'a, T>(iter: &mut impl Iterator<Item = &'a str>) -> T
where
    T: FromStr,
    T::Err: Debug,
{
    iter.next().unwrap().parse().unwrap()
}

fn main() {
    let mut input_string = String::new();

    io::stdin().read_to_string(&mut input_string).unwrap();

    let mut input_iter = input_string.split_whitespace();

    let n: usize = next(&mut input_iter);

    let mut nums = Vec::with_capacity(n);

    for _ in 0..n {
        nums.push(next::<u64>(&mut input_iter));
    }

    println!("{n}\n{nums:?}");
}
