#!/usr/bin/env bash
# Generate the public contract API reference from rustdoc (#874).
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="$root/docs/api-reference"

mkdir -p "$out"
cargo doc --no-deps --workspace \
  --target-dir "$root/target/doc-build"
cp -R "$root/target/doc-build/doc/." "$out/"
echo "Generated rustdoc API reference in $out"
