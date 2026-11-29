// use std::error::Error;

// fn main() -> Result<(), Box<dyn Error>> {
//     // Example of boxing errors
//     let result: Result<(), Box<dyn Error>> = Ok(());
//     result
// }

use std::fs::File;
use std::io::Read;
use std::{eprintln, println};
use thiserror::Error;

#[derive(Error, Debug)]
enum UptimeError {
    #[error("could not read uptime: {0}")]
    Io(#[from] std::io::Error),
    #[error("could not parse uptime: {0}")]
    ParseInt(#[from] std::num::ParseIntError),
}

fn read_uptime() -> Result<u64, UptimeError> {
    let mut uptime = String::new();
    File::open("/proc/uptime")?.read_to_string(&mut uptime)?;

    Ok(uptime.split('.').next().unwrap_or_default().parse()?)
}

fn main() {
    match read_uptime() {
        Ok(uptime) => println!("uptime: {} seconds", uptime),
        Err(err) => eprintln!("error: {}", err),
    };
}
