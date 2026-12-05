use std::path::Path;

mod creator;

pub const LAYERS: usize = 3;
pub const FILES: usize = 100;
pub const BYTES: usize = 1000000; // 1 MB
pub const CHARACTER: u8 = b'0';
pub const PATH: &str = "boom";

fn main() -> std::io::Result<()> {
    let data = vec![CHARACTER; BYTES];
    creator::fill(Path::new(PATH), 0, &data, FILES, LAYERS, PATH)?;
    creator::zip_whole_dir(Path::new(PATH))?;
    let total = FILES.pow(LAYERS as u32 + 1) * BYTES;
    println!("=== Size: {} bytes ===", total);
    Ok(())
}
