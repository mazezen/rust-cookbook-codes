use anyhow::Result;
use same_file::is_same_file;
use std::collections::HashMap;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::{env, println};
use std::{fs, io};
use tempfile::tempdir;
use walkdir::WalkDir;

fn directory_traversal() {
    let mut path = PathBuf::from("/etc/nginx");
    path.push("sites-available");
    path.push("default.conf");

    assert_eq!(path.parent(), Some(Path::new("/etc/nginx/sites-available")));
    assert_eq!(path.file_name(), Some(OsStr::new("default.conf")));
    assert_eq!(path.file_stem(), Some(OsStr::new("default")));
    assert_eq!(path.extension(), Some(OsStr::new("conf")));

    let backup = path.with_extension("conf.bak");
    assert_eq!(backup.file_name(), Some(OsStr::new("default.conf.bak")));

    let sibling = path.with_file_name("nginx.conf");
    assert_eq!(sibling, Path::new("/etc/nginx/sites-available/nginx.conf"));

    let s: &str = path.to_str().expect("path is valid UTF-8");
    println!("{s}");
}

fn create_nested_directory_tree() -> io::Result<()> {
    let root = tempdir()?;
    let nested = root.path().join("cache").join("2026").join("05");

    fs::create_dir_all(&nested)?;
    assert!(nested.is_dir());

    let leaf = nested.join("26");
    fs::create_dir(&leaf)?;
    assert!(leaf.is_dir());

    Ok(())
}

fn file_names_that_hava_been_modified_in_the_last_24_hours() -> Result<()> {
    let current_dir = env::current_dir()?;
    // println!("current_dir: {:#?}", current_dir);

    println!(
        "Entries modified in the last 24 hours in {:?}:",
        current_dir
    );

    for entry in WalkDir::new(current_dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.metadata().unwrap().is_file())
    {
        let path = entry.path();
        let metadata = entry.metadata()?;
        let modified = metadata.modified()?.elapsed()?.as_secs();
        if modified < 24 * 3600 {
            println!("{}", path.display());
        }
    }

    Ok(())
}

fn find_loops_for_given_path() {
    let mut loop_found = false;
    for entry in WalkDir::new(".")
        .follow_links(true)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let ancestor = entry
            .path()
            .ancestors()
            .skip(1)
            .find(|ancestor| is_same_file(ancestor, entry.path()).is_ok());

        if ancestor.is_some() {
            loop_found = true;
        }
        // Note: This test would only pass if there are actual symlink loops
        // println!("Loop found: {}", loop_found);
    }
}

fn recursively_find_duplicate_file_names() {
    let mut filenames = HashMap::new();

    for entry in WalkDir::new(".")
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
    {
        let f_name = String::from(entry.file_name().to_string_lossy());
        let counter = filenames.entry(f_name.clone()).or_insert(0);
        *counter += 1;

        if *counter == 2 {
            println!("{}", f_name);
        }
    }
}

fn recursively_find_all_files_with_given_predicate() -> Result<()> {
    for entry in WalkDir::new(".")
        .follow_links(true)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let f_name = entry.file_name().to_string_lossy();
        let sec = entry.metadata()?.modified()?;

        if f_name.ends_with(".json") && sec.elapsed()?.as_secs() < 86400 {
            println!("{}", entry.path().display());
        }
    }

    Ok(())
}

fn main() {
    directory_traversal();

    let _ = create_nested_directory_tree();
    let _ = file_names_that_hava_been_modified_in_the_last_24_hours();
    find_loops_for_given_path();
    recursively_find_duplicate_file_names();
    recursively_find_all_files_with_given_predicate();
}
