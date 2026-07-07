#!/usr/bin/env bash
# Path: scripts/maintenance/clean_caches.sh
# Description: Clear non-destructive package and build caches to reclaim disk.

set -euo pipefail

echo "== Cache cleanup (non-destructive) =="

if command -v apt-get >/dev/null 2>&1; then
  echo "-- apt clean"
  sudo apt-get clean || true
fi

echo "== Done =="
