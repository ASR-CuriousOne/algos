use std::{
    collections::VecDeque,
    error::Error,
    io::{self, Read},
};

fn main() -> Result<(), Box<dyn Error>> {
    let mut input = String::new();

    io::stdin().read_to_string(&mut input)?;

    let mut it = input.split_whitespace();

    macro_rules! next {
        ($t: ty) => {
            it.next().unwrap().parse::<$t>().unwrap()
        };
        ($($t:ty), +) => {
            ($(next!($t)), +)
        }
    }

    let (n, e) = next!(usize, usize);

    let mut adj_list = vec![Vec::new(); n + 1];
    let mut in_degree = vec![0; n + 1];

    for _ in 0..e {
        let (from, to) = next!(usize, usize);

        adj_list[from].push(to);

        in_degree[to] += 1;
    }

    let mut q = VecDeque::new();

    for (i, &deg) in in_degree.iter().enumerate().skip(1) {
        if deg == 0 {
            q.push_back(i);
        }
    }

    let mut topo_order = Vec::with_capacity(n);

    while let Some(curr) = q.pop_front() {
        topo_order.push(curr);

        for &child in &adj_list[curr] {
            in_degree[child] -= 1;
            if in_degree[child] == 0 {
                q.push_back(child);
            }
        }
    }

    if topo_order.len() == n {
        println!("DAG solved with order\n{topo_order:?}");
    } else {
        println!("DAG contains cyclic dependencies.");
    }

    Ok(())
}
