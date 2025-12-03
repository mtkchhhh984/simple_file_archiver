use std::fs::File;
use std::io::{self, Read, Write};
use flate2::read::ZlibDecoder;

pub fn decompress_file(input_path: &str, output_path: &str) -> io::Result<()> {
    let input_file = File::open(input_path)?;
    let mut decoder = ZlibDecoder::new(input_file);

    let mut buffer = Vec::new();
    decoder.read_to_end(&mut buffer)?;

    let mut output_file = File::create(output_path)?;
    output_file.write_all(&buffer)?;
    Ok(())
}