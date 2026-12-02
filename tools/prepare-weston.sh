#!/usr/bin/env bash
set -euo pipefail
root=$(cd -- "$(dirname -- "$0")/.." && pwd)
if [[ $# != 1 || "$1" == --help ]]; then
  printf '%s\n' 'Usage: tools/prepare-weston.sh /path/to/pristine/weston-15.0.1' 'Applies optional native pointer patch and generates viewporter bindings. Does not install anything.'
  exit 0
fi
src=$(cd -- "$1" && pwd)
grep -Eq "version[[:space:]]*:[[:space:]]*['\"]15\.0\.1['\"]" "$src/meson.build" || { echo 'Weston 15.0.1 source required' >&2; exit 1; }
protocols=$(pkg-config --variable=pkgdatadir wayland-protocols)
xml="$protocols/stable/viewporter/viewporter.xml"
test -r "$xml"
command -v wayland-scanner >/dev/null
git -C "$src" apply --check "$root/patches/weston-native-pointer.patch"
out="$src/libweston/backend-wayland"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
wayland-scanner client-header "$xml" "$tmp/viewporter-client-protocol.h"
wayland-scanner private-code "$xml" "$tmp/lab-viewporter-protocol.c"
git -C "$src" apply "$root/patches/weston-native-pointer.patch"
cp "$tmp/viewporter-client-protocol.h" "$tmp/lab-viewporter-protocol.c" "$out/"
echo 'Weston source prepared. Build and install to a separate prefix; see docs/native-controls-linux.md.'
