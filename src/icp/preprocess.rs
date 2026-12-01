use std::collections::HashMap;
use crate::Point4;

pub type VoxelKey = (i32, i32, i32);

pub fn voxel_key(p: &Point4, voxel_size: f64) -> VoxelKey {
    let x = (p.x / voxel_size).floor() as i32;
    let y = (p.y / voxel_size).floor() as i32;
    let z = (p.z / voxel_size).floor() as i32;
    (x, y, z)
}

pub fn crop_range(points: &[Point4], min_range: f64, max_range: f64) -> impl Iterator<Item = Point4> {
    let min_range_sq = min_range * min_range;
    let max_range_sq = max_range * max_range;
    points.iter().copied().filter(move |p| {
        let norm_sq = p.norm_squared();
        norm_sq >= min_range_sq && norm_sq <= max_range_sq
    })
}

pub fn voxel_downsample(point_iter: impl Iterator<Item = Point4>, voxel_size: f64) -> impl Iterator<Item = Point4> {
    // TODO: change this to a HashSet
    let mut voxel_map = HashMap::new();
    point_iter.filter_map(move |p| {
        let key = voxel_key(&p, voxel_size);
        if voxel_map.contains_key(&key) {
            None
        } else {
            voxel_map.insert(key, p);
            Some(p)
        }
    })
}
