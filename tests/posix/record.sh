#!/bin/sh
# Writes the expected files of every own test from dash. A test listed in record-with-yash.txt is
# recorded from yash. Run it with dash through `make posix-record`.

set -u

here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d "${TMPDIR:-/tmp}/psh-record.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT

dash_bin=$(command -v dash) || { echo "record.sh: dash not found" >&2; exit 2; }
yash_bin=$(command -v yash) || { echo "record.sh: yash not found" >&2; exit 2; }

for src in "$here"/*/*.sh; do
    [ -f "$src" ] || continue
    base=${src%.sh}
    name=${base#"$here"/}
    shell=$dash_bin
    if grep -qx "$name" "$here/record-with-yash.txt" 2>/dev/null; then shell=$yash_bin; fi
    rm -rf "$work/run" && mkdir "$work/run"
    (
        cd "$work/run" || exit 1
        timeout 10 "$shell" "$src" >"$work/out" 2>"$work/err" </dev/null
        echo $? >"$work/status"
    )
    cp "$work/out" "$base.out"
    cp "$work/status" "$base.status"
    if [ -s "$work/err" ]; then : >"$base.stderr"; else rm -f "$base.stderr"; fi
done
