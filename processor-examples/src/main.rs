use std::{println, thread::available_parallelism};

fn main() -> std::io::Result<()> {
    // check available parallelism
    let count = available_parallelism()?.get();
    println!("Number of available threads is {}", count);

    // check number of logical cpu cores
    println!("Number of logical cores is {}", num_cpus::get());

    Ok(())
}
