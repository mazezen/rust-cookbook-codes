use notify::event::{self, EventKind, ModifyKind};
use notify::{RecursiveMode, Watcher};
use notify_debouncer_full::new_debouncer;
use std::path::PathBuf;
use std::println;
use std::sync::mpsc;
use std::time::Duration;

fn watch_directory_for_changes() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));

    let (tx, rx) = mpsc::channel();
    let mut watcher = notify::recommended_watcher(tx)?;
    watcher.watch(&path, RecursiveMode::Recursive)?;

    println!("watching {}. Press Ctrl-C to stop.", path.display());

    for event in rx {
        let event = event?;
        match event.kind {
            EventKind::Create(_) => println!("created:  {:?}", event.paths),
            EventKind::Modify(ModifyKind::Data(_)) => {
                println!("modified: {:?}", event.paths)
            }
            EventKind::Remove(_) => println!("removed:  {:?}", event.paths),
            _ => {}
        }
    }

    Ok(())
}

fn debounce_burst_file_events() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));

    let (tx, rx) = mpsc::channel();
    let mut debouncer = new_debouncer(Duration::from_secs(1), None, tx)?;
    debouncer.watch(&path, RecursiveMode::Recursive)?;

    println!("watching {}. Press Ctrl-C to stop.", path.display());

    for result in rx {
        match result {
            Ok(events) => {
                for event in events {
                    println!("{:?}: {:?}", event.kind, event.paths);
                }
            }
            Err(errors) => {
                for error in errors {
                    eprintln!("watch error: {error:?}");
                }
            }
        }
    }

    Ok(())
}

fn main() {
    println!("File Watching......");
    println!("----------------------------------------------------------------------");

    // let _ = watch_directory_for_changes();

    let _ = debounce_burst_file_events();
}
