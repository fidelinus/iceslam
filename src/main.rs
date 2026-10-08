use std::{
    fs, io,
    path::{Path, PathBuf},
    println,
};
// use rerun;
use iceoryx2::prelude::*;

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

fn parse_points(path: &Path) -> io::Result<Vec<[f32; 4]>> {
    let bytes = fs::read(&path)?;
    Ok(bytes
        .chunks_exact(16)
        .map(|chunk| {
            std::array::from_fn(|i| f32::from_le_bytes(chunk[i * 4..i * 4 + 4].try_into().unwrap()))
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

    let node = NodeBuilder::new()
        .name(&"PointPublisher".try_into()?)
        .create::<ipc::Service>()?;
    // a service is like a channel that is declared
    let service = node.service_builder(&"kitti/cloud".try_into()?)
        .publish_subscribe::<[Point]>()
        .user_header::<CloudHeader>()
        .open_or_create()?;
    // a publisher publishes to the channel declared by the service
    let publisher = service
        .publisher_builder()
        .initial_max_slice_len(150_000) // KITTI scans are ~120k points
        .create()?;
    // let rec = rerun::RecordingStreamBuilder::new("kitti_player").spawn()?;
    for (seq, file) in files.iter().enumerate() {
        node.wait(std::time::Duration::from_millis(100))?;
        let points = parse_points(file)?;
        let sample = publisher.loan_slice_uninit(points.len())?;
        let mut sample = sample.write_from_fn(|i| { let p = points[i]; Point { x: p[0], y: p[1], z: p[2], intensity: p[3] } });
        *sample.user_header_mut() = CloudHeader { seq: seq as u64, send_ns: now_ns() };
        sample.send()?;
        // rec.log("lidar", &rerun::Points3D::new(points.iter().map(|p| [p[0], p[1], p[2]])))?;
        // std::thread::sleep(std::time::Duration::from_millis(10));
    }
    Ok(())
}
