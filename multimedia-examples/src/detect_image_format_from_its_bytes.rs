use std::path::Path;

use anyhow::Result;
use image::ImageFormat;

fn detect(bytes: &[u8]) -> Result<ImageFormat> {
    Ok(image::guess_format(bytes)?)
}

fn main() -> Result<()> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/sample.png");
    let bytes = std::fs::read(&path)?;

    let format = detect(&bytes)?;
    println!("{:?} ({})", format, format.to_mime_type());
    Ok(())
}
