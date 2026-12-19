#!/bin/sh
set -eu
cd "$(dirname "$0")"
mkdir -p build
sed '/^#\[total\]$/d; /^    requires /d; /^    ensures /d' escrow/src/lib.rt > build/lib.rs
rustc --edition 2024 -C overflow-checks=yes test.rs -o build/check
build/check
