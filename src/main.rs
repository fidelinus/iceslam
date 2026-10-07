use std::{
    fs, io,
    path::{Path, PathBuf},
    println,
};

fn parse_points(path: &Path) -> io::Result<Vec<[f32; 4]>> {
    let bytes = fs::read(&path)?;
    Ok(bytes
        .chunks_exact(16)
        .map(|chunk| {
            std::array::from_fn(|i| f32::from_le_bytes(chunk[i * 4..i * 4 + 4].try_into().unwrap()))
        })
        .collect())
}

fn main() -> io::Result<()> {
    let folder = PathBuf::from(std::env::args().nth(1).expect("usage: player <folder>"));
    let mut files: Vec<PathBuf> = fs::read_dir(&folder)?
        .map(|e| e.map(|e| e.path()))
        .collect::<io::Result<_>>()?;
    files.sort();

    for file in &files {
        let points = parse_points(file)?;
        println!("{}: {} points", file.display(), points.len());
    }
    Ok(())
}
