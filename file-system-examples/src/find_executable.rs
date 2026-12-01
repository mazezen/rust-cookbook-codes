use which::{which, which_all};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cargo = which("cargo")?;
    println!("cargo resolves to {}", cargo.display());

    assert!(cargo.is_absolute());

    for path in which_all("cargo")? {
        println!("candidate: {}", path.display());
    }

    match which("definitely-not-a-real-binary") {
        Ok(path) => println!("found at {}", path.display()),
        Err(error) => println!("not on PATH: {error}"),
    }

    Ok(())
}
