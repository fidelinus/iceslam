#!/usr/bin/env bash
# Download a single KITTI Odometry Velodyne sequence without fetching the full 80 GB zip.
# Requires: pip install remotezip
# Usage: ./download_kitti_seq.sh <sequence 0-21> <output_dir>
set -euo pipefail

if [ $# -ne 2 ]; then
  echo "usage: $0 <sequence 0-21> <output_dir>" >&2
  exit 1
fi

SEQ=$(printf "%02d" "$((10#$1))")
OUT=$2
URL=https://s3.eu-central-1.amazonaws.com/avg-kitti/data_odometry_velodyne.zip

mkdir -p "$OUT"
cd "$OUT"

remotezip -l "$URL" \
  | awk -v seq="$SEQ" '$4 ~ "sequences/" seq "/velodyne/.*\\.bin$" {print $4}' \
  | xargs -r remotezip "$URL"

echo "Done: $OUT/dataset/sequences/$SEQ/velodyne"