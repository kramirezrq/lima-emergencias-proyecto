#!/bin/sh
# Cross-compilation helper: use an isolated toolchain; no SDK or service installation.
set -eu
: "${AGUILA_TOOLCHAIN_HOME:?private cross-toolchain directory required}"
: "${CARGO_HOME:?Cargo cache required}"
: "${CARGO_TARGET_DIR:?isolated Windows target required}"
S=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd -P)
T=$(CDPATH= cd -- "$AGUILA_TOOLCHAIN_HOME" && pwd -P)
export UV_THREADPOOL_SIZE=2 GOMAXPROCS=2
export LD_LIBRARY_PATH="$T/llvm/usr/lib/aarch64-linux-gnu:$T/llvm/usr/lib/llvm-18/lib"
export PATH="$T/xwin/bin:$T/llvm/usr/bin:$T/llvm/usr/lib/llvm-18/bin:$T/node-v22.16.0-linux-arm64/bin:$PATH"
export RUSTUP_HOME="$T/rustup" XWIN_CACHE_DIR="$T/windows-sdk" XWIN_ARCH=x86_64
# Broad fallback FIRST, precise source/toolchain rules LAST. Verify the resulting PE, not flags alone.
export RUSTFLAGS="--remap-path-prefix=/home=/build --remap-path-prefix=$HOME=/build/user --remap-path-prefix=$T=/toolchain --remap-path-prefix=$CARGO_HOME=/toolchain/cargo --remap-path-prefix=$S=/curso/lima"
unset CARGO_ENCODED_RUSTFLAGS
cd "$S/adaptadores/aguila-tauri/ui"
npm run tauri build -- --runner cargo-xwin --target x86_64-pc-windows-msvc --no-bundle
