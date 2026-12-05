use std::{fs, io::Write, path::Path};
use zip::{ZipWriter, write::SimpleFileOptions};

fn zip_dir(dir: &Path, data: &[u8], files: usize, path: &str) -> std::io::Result<()> {
    let zip_path = dir.with_extension("zip");
    let zip_file = fs::File::create(&zip_path)?;
    let mut writer = ZipWriter::new(zip_file);
    let options = SimpleFileOptions::default();
    for i in 0..files {
        writer
            .start_file(format!("{}{}", path, i), options)
            .map_err(std::io::Error::other)?;
        writer.write_all(data)?;
    }
    writer.finish().map_err(std::io::Error::other)?;
    fs::remove_dir(dir)
}

fn zip_tree(writer: &mut ZipWriter<fs::File>, base: &Path, dir: &Path) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            zip_tree(writer, base, &path)?;
        } else {
            let rel = path.strip_prefix(base).unwrap();
            writer
                .start_file(rel.to_string_lossy(), SimpleFileOptions::default())
                .map_err(std::io::Error::other)?;
            std::io::copy(&mut fs::File::open(&path)?, writer)?;
        }
    }
    Ok(())
}

pub fn zip_whole_dir(dir: &Path) -> std::io::Result<()> {
    let zip_path = dir.with_extension("zip");
    let zip_file = fs::File::create(&zip_path)?;
    let mut writer = ZipWriter::new(zip_file);
    zip_tree(&mut writer, dir, dir)?;
    writer.finish().map_err(std::io::Error::other)?;
    fs::remove_dir_all(dir)
}

pub fn fill(
    dir: &Path,
    depth: usize,
    data: &[u8],
    files: usize,
    layers: usize,
    path: &str,
) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    if depth == layers {
        return zip_dir(dir, data, files, path);
    }
    for i in 0..files {
        let p = dir.join(format!("{}{}", path, i));
        fill(&p, depth + 1, data, files, layers, path)?;
    }
    Ok(())
}
