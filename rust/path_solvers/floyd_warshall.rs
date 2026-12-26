use std::{
    error::Error,
    io::{self, BufWriter, Read, Write},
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
        };
    }

    let (n, m) = next!(usize, usize);

    let mut adj_list = vec![Vec::new(); n + 1];

    for _ in 0..m {
        let (from, to, weight) = next!(usize, usize, i64);

        adj_list[from].push((to, weight));
        adj_list[to].push((from, weight));
    }

    let mut distance_matrix = vec![vec![None; n + 1]; n + 1];

    for i in 0..=n {
        distance_matrix[i][i] = Some(0);
        for &(to, weight) in &adj_list[i] {
            distance_matrix[i][to] = Some(weight);
        }
    }

    for int in 1..=n {
        for src in 1..=n {
            let Some(src_to_int) = distance_matrix[src][int] else {
                continue;
            };

            #[expect(clippy::needless_range_loop)]
            for dst in 1..=n {
                if let Some(int_to_dst) = distance_matrix[int][dst] {
                    let new_dist = src_to_int + int_to_dst;
                    if distance_matrix[src][dst].is_none_or(|d| new_dist < d) {
                        distance_matrix[src][dst] = Some(new_dist);
                    }
                }
            }
        }
    }

    let has_neg_cycle = (1..=n).any(|i| distance_matrix[i][i].is_some_and(|d| d < 0));

    let mut out = BufWriter::new(io::stdout().lock());

    if has_neg_cycle {
        writeln!(out, "Negative cycle detected!")?;
    }

    write!(out, "{:>4} |", "")?;
    for j in 1..=n {
        write!(out, "{j:>6}")?;
    }
    writeln!(out)?;
    writeln!(out, "-----+{}", "-".repeat(n * 6))?;

    for (i, row) in distance_matrix.iter().enumerate().skip(1) {
        write!(out, "{i:>4} |")?;
        for cell in row.iter().skip(1) {
            match cell {
                Some(d) => write!(out, "{d:>6}")?,
                None => write!(out, "{:>6}", "inf")?,
            }
        }
        writeln!(out)?;
    }

    Ok(())
}
