use std::{
    error::Error,
    io::{self, Read},
};

fn main() -> Result<(), Box<dyn Error>> {
    let mut input = String::new();

    io::stdin().read_to_string(&mut input)?;

    let mut it = input.split_whitespace();

    macro_rules! next {
        ($t:ty) => {
            it.next().unwrap().parse::<$t>().unwrap()
        };
        ($($t:ty), +) => {
            ($(next!($t)), +)
        }
    }

    let (n, e) = next!(usize, usize);

    let mut edges = Vec::with_capacity(e);
    let mut distances: Vec<Option<i64>> = vec![None; n + 1];
    distances[1] = Some(0);

    for _ in 0..e {
        let (from, to, weight) = next!(usize, usize, i64);

        edges.push((from, to, weight));
    }

    for i in 0..n {
        let mut is_updated = false;
        for &(from, to, weight) in &edges {
            if let Some(from_dist) = distances[from]
                && (distances[to].is_none_or(|d| from_dist + weight < d))
            {
                if i == n - 1 {
                    println!("-1");
                    return Ok(());
                }

                distances[to] = Some(from_dist + weight);
                is_updated = true;
            }
        }
        if !is_updated {
            break;
        }
    }

    for dist in distances.iter().skip(1) {
        match dist {
            Some(d) => print!("{d:>3} "),
            None => print!("inf "),
        }
    }
    println!();

    Ok(())
}
