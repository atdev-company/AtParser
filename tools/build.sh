#!/bin/sh
# Builds the two Rust extension modules and puts them inside the atparser package.
#   PYTHON=/path/to/python JOBS=6 tools/build.sh [--offline]
set -eu
ROOT=$(cd "$(dirname "$0")/.." && pwd)
PYTHON=${PYTHON:-python3}
JOBS=${JOBS:-6}
TARGET=${CARGO_TARGET_DIR:-$ROOT/target}
# no paths of the build machine in the binaries
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$ROOT=. --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=cargo --remap-path-prefix=$TARGET=target"
for crate in atparser_rs atparser_e2e; do
    PYO3_PYTHON=$PYTHON CARGO_TARGET_DIR="$TARGET/$crate" cargo build --release --locked -j "$JOBS" "$@" \
        --manifest-path "$ROOT/native_rs/$crate/Cargo.toml"
    cp "$TARGET/$crate/release/lib$crate.so" "$ROOT/atparser/$crate.abi3.so"
    echo "built $ROOT/atparser/$crate.abi3.so"
done
# table of the regex patterns compiled at import, made from the source alone (faster import; atparser/_recache.bin is never committed)
"$PYTHON" -I "$ROOT/tools/mk_recache.py" "$ROOT"
