use std::{
    fs, io,
    path::{Path, PathBuf},
    println,
};
use iceoryx2::prelude::*;
use iceslam::icp::{self, preprocess};
use iceslam::{Point4, Scalar};

#[derive(Debug, Clone, Copy, ZeroCopySend)]
#[repr(C)]
#[type_name("Point")]
pub struct Point {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub intensity: f32,
}

#[derive(Debug, Default, Clone, Copy, ZeroCopySend)]
#[repr(C)]
#[type_name("CloudHeader")]
pub struct CloudHeader {
    pub seq: u64,
    pub send_ns: u64,
}

fn parse_points(path: &Path) -> io::Result<Vec<Point4>> {
    let bytes = fs::read(&path)?;
    Ok(bytes
        .chunks_exact(16)
        .map(|chunk| {
            let coords: [Scalar; 4] = std::array::from_fn(|i| f32::from_le_bytes(chunk[i * 4..i * 4 + 4].try_into().unwrap()) as Scalar);
            Point4::from(coords)
        })
        .collect())
}

fn now_ns() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos() as u64
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = PathBuf::from(std::env::args().nth(1).expect("usage: player <folder>"));
    let mut files: Vec<PathBuf> = fs::read_dir(&folder)?
        .map(|e| e.map(|e| e.path()))
        .collect::<io::Result<_>>()?;
    files.sort();
    let rec = rerun::RecordingStreamBuilder::new("kitti_player").spawn()?;
    let voxel_size = 0.1;
    for (_seq, file) in files.iter().enumerate() {
        let points = parse_points(file)?;
        let downsampled_points = preprocess::voxel_downsample(points.iter().cloned(), voxel_size);
        rec.log("lidar", &rerun::Points3D::new(points.iter().map(|p| [p[0], p[1], p[2]])))?;
        rec.log("lidar - downsampled", &rerun::Points3D::new(downsampled_points.map(|p| [p[0], p[1], p[2]])))?;
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    Ok(())
}
