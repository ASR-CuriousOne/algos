use std::{
    collections::BinaryHeap,
    error::Error,
    io::{self, Read},
};

#[derive(Clone, Copy, PartialEq, Eq)]
struct Node(usize);

#[derive(Clone, Copy)]
struct Edge {
    to: Node,
    weight: u64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct QueueItem {
    dist: u64,
    node: Node,
}

impl Ord for QueueItem {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other
            .dist
            .cmp(&self.dist)
            .then_with(|| other.node.0.cmp(&self.node.0))
    }
}

impl PartialOrd for QueueItem {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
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
        ($t:ty;$n:expr) => {
            (0..$n).map(|_| next!($t)).collect::<Vec<_>>()
        };
        ($($t:ty),+) => {
            ($(next!($t)), +)
        };

    }

    let (n, e) = next!(usize, usize);
    let mut adj_list = vec![Vec::new(); n + 1];
    let mut min_heap = BinaryHeap::new();
    let mut distances = vec![None; n + 1];

    for _ in 0..e {
        let (from, to, weight) = next!(usize, usize, u64);
        let (from, to) = (Node(from), Node(to));

        adj_list[from.0].push(Edge { to, weight });
        adj_list[to.0].push(Edge { to: from, weight });
    }

    let start = Node(next!(usize));
    min_heap.push(QueueItem {
        dist: 0,
        node: start,
    });

    distances[start.0] = Some(0);

    while let Some(curr) = min_heap.pop() {
        if distances[curr.node.0].is_some_and(|d| curr.dist > d) {
            continue;
        }

        for &edge in &adj_list[curr.node.0] {
            if distances[edge.to.0].is_none_or(|d| d > curr.dist + edge.weight) {
                let new_dist = curr.dist + edge.weight;
                distances[edge.to.0] = Some(new_dist);
                min_heap.push(QueueItem {
                    dist: new_dist,
                    node: edge.to,
                });
            }
        }
    }

    for (i, &dist) in distances.iter().enumerate().skip(1) {
        match dist {
            Some(d) => println!("Vertex {i} at distance {d} from vertex {}", start.0),
            None => println!("Vertex {i} at distance inf from vertex {}", start.0),
        }
    }

    Ok(())
}
