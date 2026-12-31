#!/bin/sh
# Builds the two Rust extension modules and puts them inside the atparser package.
#   PYTHON=/path/to/python JOBS=6 tools/build.sh [--offline]
# The build is optimised with the shipped execution profile (PGO) when the compiler can use it;
# ATPARSER_PGO=0 turns that off. The profile changes speed only, never results.
set -eu
ROOT=$(cd "$(dirname "$0")/.." && pwd)
PYTHON=${PYTHON:-python3}
JOBS=${JOBS:-6}
TARGET=${CARGO_TARGET_DIR:-$ROOT/target}
# no paths of the build machine in the binaries
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$ROOT=. --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=cargo --remap-path-prefix=$TARGET=target"

# The profile names functions as one compiler release on one kind of machine does: another release
# finds none of them, so it is used only where it matches.
PROFILE=$ROOT/native_rs/pgo.profdata.xz
if [ "${ATPARSER_PGO:-1}" != 0 ] && [ -f "$PROFILE" ]; then
    read -r NEED_RUSTC NEED_HOST < "$ROOT/native_rs/pgo.rustc"
    rustc_is() { rustc -vV 2>/dev/null | sed -n "s/^$1: //p"; }
    if [ "$(rustc_is release)" != "$NEED_RUSTC" ] && command -v rustup >/dev/null 2>&1 &&
        rustup toolchain list 2>/dev/null | grep -q "^$NEED_RUSTC-"; then
        export RUSTUP_TOOLCHAIN="$NEED_RUSTC"
    fi
    if [ "$(rustc_is release)" = "$NEED_RUSTC" ] && [ "$(rustc_is host)" = "$NEED_HOST" ]; then
        mkdir -p "$TARGET"
        # the name carries the content, so that cargo rebuilds when the profile changes
        USE=$TARGET/pgo-$(cksum < "$PROFILE" | cut -d' ' -f1).profdata
        "$PYTHON" -I -c 'import lzma,sys; open(sys.argv[2],"wb").write(lzma.open(sys.argv[1]).read())' "$PROFILE" "$USE"
        # changed functions simply go without their counts: no warnings about them
        export RUSTFLAGS="$RUSTFLAGS -Cprofile-use=$USE -Cllvm-args=-no-pgo-warn-mismatch"
        echo "building with the shipped profile (PGO)"
    else
        echo "building without PGO (same results, slower): the profile needs rustc $NEED_RUSTC on $NEED_HOST, see README"
    fi
fi

for crate in atparser_rs atparser_e2e; do
    PYO3_PYTHON=$PYTHON CARGO_TARGET_DIR="$TARGET/$crate" cargo build --release --locked -j "$JOBS" "$@" \
        --manifest-path "$ROOT/native_rs/$crate/Cargo.toml"
    cp "$TARGET/$crate/release/lib$crate.so" "$ROOT/atparser/$crate.abi3.so"
    echo "built $ROOT/atparser/$crate.abi3.so"
done
# table of the regex patterns compiled at import, made from the source alone (faster import; atparser/_recache.bin is never committed)
"$PYTHON" -I "$ROOT/tools/mk_recache.py" "$ROOT"
