use std::{
    error::Error,
    io::{self, Read},
};

use data_structures::DS;

fn main() -> Result<(), Box<dyn Error>> {
    let mut input = String::new();

    io::stdin().read_to_string(&mut input)?;

    let mut it = input.split_whitespace();

    macro_rules! next {
        ($t: ty) => {
            it.next().unwrap().parse::<$t>().unwrap()
        };
        ($($t: ty), +) => {
            ($(next!($t)), +)
        }
    }

    let (n, e) = next!(usize, usize);

    let mut adj_list = vec![Vec::new(); n + 1];
    let mut edges = Vec::with_capacity(e);

    for _ in 0..e {
        let (node_u, node_v, weight) = next!(usize, usize, i64);

        edges.push((node_u, node_v, weight));
    }

    edges.sort_unstable_by_key(|&(_u, _v, weight)| weight);

    let mut ds = DS::new(n);

    let mut cost = 0;

    for &(u, v, weight) in &edges {
        if ds.unite(u, v) {
            adj_list[u].push((v, weight));
            adj_list[v].push((u, weight));
            cost += weight;
        }
    }

    println!("Cost: {cost}");

    for (vert, list) in adj_list.iter().enumerate().skip(1) {
        print!("{vert:>3} | ");

        for (neighbour, weight) in list {
            print!("{neighbour:>3},{weight:>3} ");
        }
        println!();
    }

    Ok(())
}
