use std::{
    error::Error,
    time::{Duration, Instant},
};

mod arrays;
mod bubble;
mod merge;
mod quick;
mod radix;
mod std_sort;
mod utils;

use bubble::Bubble;
use merge::Merge;
use quick::Quick;
use radix::RadixBase10;
use radix::RadixOptimal;
use std_sort::{StdSort, StdSortUnstable};

use arrays::{Random, Reverse, Sorted};

use utils::fmt_time;

pub trait Sorter {
    fn name(&self) -> &'static str;
    fn sort(&self, a: &mut [u64]);
}

pub trait Array {
    fn name(&self) -> &'static str;
    fn init(&mut self, a: &mut [u64]);
}

const SIZE: usize = 10_000;
const NUM_OF_WARMUPS: u32 = 3;
const NUM_OF_ITERS: u32 = 10;

fn run_benchmark(
    sorter: &dyn Sorter,
    array: &mut dyn Array,
) -> Result<(Duration, Duration, Duration), Box<dyn Error>> {
    let mut a = vec![0; SIZE];
    array.init(&mut a);

    //println!("Warm Runs for {sorter_name} with {array_type} array...");

    for _ in 0..NUM_OF_WARMUPS {
        sorter.sort(&mut a);
        if !a.is_sorted() {
            return Err(format!("Sorter {} not working", sorter.name()).into());
        }
        array.init(&mut a);
    }

    //println!("Running benchmark for {sorter_name} with {array_type} array...");

    let mut total_duration = Duration::ZERO;
    let mut worst_duration = Duration::ZERO;

    for _ in 0..NUM_OF_ITERS {
        let start = Instant::now();
        sorter.sort(&mut a);
        let elapsed_s = start.elapsed();

        total_duration += elapsed_s;
        worst_duration = worst_duration.max(elapsed_s);

        array.init(&mut a);
    }
    let avg_duration = total_duration / NUM_OF_ITERS;

    let (ad, ad_unit) = fmt_time(avg_duration.as_secs_f64());
    let (wd, wd_unit) = fmt_time(worst_duration.as_secs_f64());
    let (td, td_unit) = fmt_time(total_duration.as_secs_f64());

    println!(
        "{:<30} {:<8} {ad:>10.2} {ad_unit:<2} {wd:>12.2} {wd_unit:<2} {td:>12.2} {td_unit:<2}",
        sorter.name(),
        array.name()
    );

    Ok((avg_duration, worst_duration, total_duration))
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("Running benchmarks on arrays of size {SIZE} with {NUM_OF_ITERS} iterations.");

    println!(
        "{:<30} {:<8} {:>13} {:>15} {:>15}",
        "Sorter", "Case", "Avg", "Worst", "Total"
    );
    println!("{:-<85}", "");

    let sorters: [&dyn Sorter; 7] = [
        &Bubble,
        &Merge,
        &Quick,
        &RadixBase10,
        &RadixOptimal,
        &StdSort,
        &StdSortUnstable,
    ];

    let mut arrays: [Box<dyn Array>; 3] = [
        Box::new(Sorted),
        Box::new(Reverse),
        Box::new(Random::new(42)),
    ];

    for sorter in sorters {
        for array in &mut arrays {
            run_benchmark(sorter, array.as_mut())?;
        }
    }

    Ok(())
}
