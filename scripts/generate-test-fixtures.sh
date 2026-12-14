#!/usr/bin/env bash
set -euo pipefail

# Generates synthetic, non-copyrighted test fixtures (camera.mp4, master.wav, artwork)
# in a temporary directory for manual local testing. Never commit generated media.

OUT_DIR="${1:-/tmp/djcs-test-fixtures}"
mkdir -p "$OUT_DIR"

ffmpeg -y -f lavfi -i testsrc=size=1080x1920:rate=30:duration=5 \
  -f lavfi -i sine=frequency=440:sample_rate=44100:duration=5 \
  -c:v libx264 -pix_fmt yuv420p -c:a aac \
  "$OUT_DIR/camera.mp4"

ffmpeg -y -f lavfi -i sine=frequency=880:sample_rate=48000:duration=6 \
  -ac 2 "$OUT_DIR/master.wav"

ffmpeg -y -f lavfi -i color=c=#C83232:s=440x440 -frames:v 1 "$OUT_DIR/track-1.png"
ffmpeg -y -f lavfi -i color=c=#1E293B:s=440x440 -frames:v 1 "$OUT_DIR/track-2.png"

echo "Synthetic fixtures generated in: $OUT_DIR"
