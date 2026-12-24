use core::fmt;
use std::{error::Error, time::Instant};

const SIZE: usize = 100_000;
const NUM_OF_WARMUPS: u32 = 3;
const NUM_OF_ITERS: u32 = 100;
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn fill_random_slice(&mut self, random_vec: &mut [u64]) {
        for i in random_vec.iter_mut() {
            *i = self.next_u64();
        }
    }
}

#[derive(Debug)]
enum TimeUnit {
    Second,
    Millisecond,
    Microsecond,
    Nanosecond,
    Picosecond,
}

impl TimeUnit {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Second => "s",
            Self::Millisecond => "ms",
            Self::Microsecond => "us",
            Self::Nanosecond => "ns",
            Self::Picosecond => "ps",
        }
    }
}

impl fmt::Display for TimeUnit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

fn fmt_time(time_s: f64) -> (f64, TimeUnit) {
    if time_s >= 1.0 {
        (time_s, TimeUnit::Second)
    } else if time_s >= 1e-3 {
        (time_s * 1e3, TimeUnit::Millisecond)
    } else if time_s >= 1e-6 {
        (time_s * 1e6, TimeUnit::Microsecond)
    } else if time_s >= 1e-9 {
        (time_s * 1e9, TimeUnit::Nanosecond)
    } else {
        (time_s * 1e12, TimeUnit::Picosecond)
    }
}

fn bubble_sort<T>(a: &mut [T])
where
    T: Ord,
{
    let n = a.len();

    if n <= 1 {
        return;
    }

    for pass in 0..n - 1 {
        let mut is_sorted = true;
        for i in 0..n - 1 - pass {
            if a[i] > a[i + 1] {
                a.swap(i, i + 1);
                is_sorted = false;
            }
        }

        if is_sorted {
            break;
        }
    }
}

fn merge_sort_rec<T>(a: &mut [T], temp: &mut [T])
where
    T: Ord + Copy,
{
    let slice_size = a.len();

    if slice_size <= 1 {
        return;
    }

    let mid = slice_size / 2;
    merge_sort_rec(&mut a[..mid], &mut temp[..mid]);
    merge_sort_rec(&mut a[mid..], &mut temp[mid..]);

    let (mut i, mut j): (usize, usize) = (0, mid);
    let mut k: usize = 0;
    while i < mid && j < slice_size {
        if a[i] <= a[j] {
            temp[k] = a[i];
            i += 1;
        } else {
            temp[k] = a[j];
            j += 1;
        }

        k += 1;
    }

    if i < mid {
        temp[k..].copy_from_slice(&a[i..mid]);
    } else {
        temp[k..].copy_from_slice(&a[j..slice_size]);
    }

    a.copy_from_slice(temp);
}

fn merge_sort<T>(a: &mut [T])
where
    T: Ord + Copy,
{
    let mut temp = a.to_vec();
    merge_sort_rec(a, &mut temp);
}

fn quick_sort<T>(a: &mut [T])
where
    T: Ord,
{
    let n = a.len();

    if n <= 1 {
        return;
    }

    a.swap(n / 2, n - 1);

    let mut i: usize = 0;
    for j in 0..n - 1 {
        if a[j] < a[n - 1] {
            a.swap(i, j);
            i += 1;
        }
    }

    a.swap(i, n - 1);

    if i > 0 {
        quick_sort(&mut a[..i]);
    }
    quick_sort(&mut a[i + 1..]);
}

fn run_benchmark(
    sorter: impl Fn(&mut [u64]),
    mut initializer: impl FnMut(&mut [u64]),
    sorter_name: &str,
    array_type: &str,
) -> Result<(f64, f64, f64), Box<dyn Error>> {
    let mut a: Vec<u64> = vec![0; SIZE];
    initializer(&mut a);

    //println!("Warm Runs for {sorter_name} with {array_type} array...");

    for _ in 0..NUM_OF_WARMUPS {
        sorter(&mut a);
        if !a.is_sorted() {
            return Err(format!("Sorter {sorter_name} not working").into());
        }
        initializer(&mut a);
    }

    //println!("Running benchmark for {sorter_name} with {array_type} array...");

    let (mut total_duration, mut worst_duration): (f64, f64) = (0.0, 0.0);

    for _ in 0..NUM_OF_ITERS {
        let start = Instant::now();
        sorter(&mut a);
        let elapsed_s = start.elapsed().as_secs_f64();

        total_duration += elapsed_s;
        worst_duration = worst_duration.max(elapsed_s);

        initializer(&mut a);
    }
    let avg_duration = total_duration / f64::from(NUM_OF_ITERS);

    let (ad, ad_unit) = fmt_time(avg_duration);
    let (wd, wd_unit) = fmt_time(worst_duration);
    let (td, td_unit) = fmt_time(total_duration);

    println!(
        "{sorter_name:<14} {array_type:<8} {ad:>10.2} {ad_unit:<2} {wd:>12.2} {wd_unit:<2} {td:>12.2} {td_unit:<2}"
    );

    Ok((avg_duration, worst_duration, total_duration))
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut rng = Rng::new(42);

    let sorted_initializer = |a: &mut [u64]| {
        for (i, v) in a.iter_mut().enumerate() {
            *v = i as u64;
        }
    };
    let reverse_initializer = |a: &mut [u64]| {
        for (i, v) in a.iter_mut().rev().enumerate() {
            *v = i as u64;
        }
    };
    let mut random_initializer = |a: &mut [u64]| {
        rng.fill_random_slice(a);
    };

    println!(
        "{:<14} {:<8} {:>13} {:>15} {:>15}",
        "Sorter", "Case", "Avg", "Worst", "Total"
    );
    println!("{:-<69}", "");

    run_benchmark(bubble_sort, sorted_initializer, "bubble", "sorted")?;
    run_benchmark(bubble_sort, reverse_initializer, "bubble", "reverse")?;
    run_benchmark(bubble_sort, &mut random_initializer, "bubble", "random")?;

    run_benchmark(merge_sort, sorted_initializer, "merge", "sorted")?;
    run_benchmark(merge_sort, reverse_initializer, "merge", "reverse")?;
    run_benchmark(merge_sort, &mut random_initializer, "merge", "random")?;

    run_benchmark(quick_sort, sorted_initializer, "quick", "sorted")?;
    run_benchmark(quick_sort, reverse_initializer, "quick", "reverse")?;
    run_benchmark(quick_sort, &mut random_initializer, "quick", "random")?;

    Ok(())
}
