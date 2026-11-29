#!/bin/sh
# Makes the files of a GitHub Release that routers fetch for online updates:
#   kullabox-<ver>-wr3000-v1.bin and latest.json {version, file, sha256, notes}
# Usage: tools/release.sh 1.7 path/to/sysupgrade.bin "short notes"   -> files in dist/
set -e
ver="$1"; img="$2"; notes="${3:-}"
[ -n "$ver" ] && [ -f "$img" ] || { echo "usage: $0 <version> <image.bin> [notes]"; exit 1; }
mkdir -p dist
file="kullabox-$ver-wr3000-v1.bin"
cp "$img" "dist/$file"
sum=$(sha256sum "dist/$file" | cut -d' ' -f1)
printf '{"version":"KullaBox %s","file":"%s","sha256":"%s","notes":%s}\n' "$ver" "$file" "$sum" \
  "$(printf '%s' "$notes" | python3 -c 'import json,sys; print(json.dumps(sys.stdin.read()))')" > dist/latest.json
cat dist/latest.json
echo "Upload dist/$file and dist/latest.json to a GitHub Release tagged v$ver (mark it latest)."
