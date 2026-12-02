use std::path::Path;
use std::println;

use anyhow::Result;
use image::DynamicImage;
use image::imageops::FilterType;

fn thumbnail(source: &Path, max_edge: u32) -> Result<DynamicImage> {
    let image = image::open(source)?;
    Ok(image.resize(max_edge, max_edge, FilterType::Lanczos3))
}

fn main() -> Result<()> {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/sample.png");
    println!("source: {:#?}", source);
    let thumb = thumbnail(&source, 64)?;

    let out = std::env::temp_dir().join("thumbnail.jpg");
    thumb.save(&out)?;
    println!(
        "wrote {}x{} thumbnail to {}",
        thumb.width(),
        thumb.height(),
        out.display()
    );
    Ok(())
}
