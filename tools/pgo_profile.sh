#!/bin/sh
# For maintainers: makes native_rs/pgo.profdata.xz, the execution profile that tools/build.sh uses.
#   PYTHON=/path/to/python tools/pgo_profile.sh DOCUMENT_DIR...
# Give folders of sample documents of all formats that may be used for this (never test or evaluation files).
# The profile holds function names and counts, no document text. Needs "rustup component add llvm-tools".
# Run it again after larger source changes or for a new compiler release; unchanged functions keep their counts.
set -eu
[ $# -gt 0 ] || { echo "usage: $0 DOCUMENT_DIR..." >&2; exit 2; }
ROOT=$(cd "$(dirname "$0")/.." && pwd)
PYTHON=${PYTHON:-python3}
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
PROFDATA=$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/llvm-profdata
[ -x "$PROFDATA" ] || { echo "llvm-profdata is missing: rustup component add llvm-tools" >&2; exit 2; }

ATPARSER_PGO=0 RUSTFLAGS="-Cprofile-generate=$WORK/build" CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}/pgo-generate" \
    PYTHON="$PYTHON" "$ROOT/tools/build.sh"
# only what the training run writes counts, not what the build scripts wrote
LLVM_PROFILE_FILE="$WORK/train/%m-%p.profraw" "$PYTHON" -B "$ROOT/tools/pgo_train.py" "$WORK/out" "$@"
"$PROFDATA" merge --sparse -o "$WORK/pgo.profdata" "$WORK"/train/*.profraw
if "$PROFDATA" merge --sparse --text -o - "$WORK/pgo.profdata" | grep -E '/home/|/Users/|/root/|/tmp/'; then
    echo "the profile names local paths; not written" >&2
    exit 1
fi
"$PYTHON" -I -c 'import lzma,sys; lzma.open(sys.argv[2],"wb",preset=9).write(open(sys.argv[1],"rb").read())' \
    "$WORK/pgo.profdata" "$ROOT/native_rs/pgo.profdata.xz"
echo "$(rustc -vV | sed -n 's/^release: //p') $(rustc -vV | sed -n 's/^host: //p')" > "$ROOT/native_rs/pgo.rustc"
ls -l "$ROOT/native_rs/pgo.profdata.xz"
echo "now run tools/build.sh"
