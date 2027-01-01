use std::{
    error::Error,
    io::{self, Read},
};

fn dfs(
    u: usize,
    p: usize,
    timer: &mut usize,
    in_times: &mut [usize],
    out_times: &mut [usize],
    adj_list: &[Vec<usize>],
) {
    *timer += 1;
    in_times[u] = *timer;

    for &v in &adj_list[u] {
        if v != p {
            dfs(v, u, timer, in_times, out_times, adj_list);
        }
    }
    out_times[u] = *timer;
}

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

    let n = next!(usize);

    let mut adj_list = vec![Vec::new(); n + 1];

    for _ in 0..n - 1 {
        let (u, v) = next!(usize, usize);

        adj_list[u].push(v);
        adj_list[v].push(u);
    }

    let mut timer = 0;

    let mut in_times = vec![0; n + 1];
    let mut out_times = vec![0; n + 1];

    dfs(1, 0, &mut timer, &mut in_times, &mut out_times, &adj_list);

    println!("In times: {:?}", &in_times[1..]);
    println!("Out times: {:?}", &out_times[1..]);

    Ok(())
}
