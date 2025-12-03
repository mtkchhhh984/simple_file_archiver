use std::fs::File;
use std::io::{self, Read, Write};
use flate2::write::ZlibEncoder;
use flate2::Compression;

pub fn compress_file(input_path: &str, output_path: &str) -> io::Result<()> {
    let mut input_file = File::open(input_path)?;
    let mut buffer = Vec::new();
    input_file.read_to_end(&mut buffer)?;

    let output_file = File::create(output_path)?;
    let mut encoder = ZlibEncoder::new(output_file, Compression::default());
    encoder.write_all(&buffer)?;
    encoder.finish()?;
    Ok(())
}