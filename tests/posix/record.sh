#!/bin/sh
# Writes the expected files of every own test from dash. A test listed in record-with-yash.txt is
# recorded from yash. The L3 cases (tests/l3) are recorded from `zsh -f`, the compat cases (tests/compat) from bash. It also writes smoosh-ref.txt: the smoosh tests that dash or yash passes.
# Run it with dash through `make posix-record`.

set -u

here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d "${TMPDIR:-/tmp}/psh-record.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT

dash_bin=$(command -v dash) || { echo "record.sh: dash not found" >&2; exit 2; }
yash_bin=$(command -v yash) || { echo "record.sh: yash not found" >&2; exit 2; }
zsh_bin=$(command -v zsh) || { echo "record.sh: zsh not found" >&2; exit 2; }
bash_bin=$(command -v bash) || { echo "record.sh: bash not found" >&2; exit 2; }
# The bash of the dev shell has no programmable completion: the cases of bash-completion need one.
full_bash=$(command -v -- "${PUMICE_BASH:-/run/current-system/sw/bin/bash}") || { echo "record.sh: bash with completion not found: set PUMICE_BASH" >&2; exit 2; }

# Tests that start "sh" get dash, as in run.sh.
mkdir "$work/bin"
ln -s "$dash_bin" "$work/bin/sh"
PATH=$work/bin:$PATH
export PATH
limit=10
limit_bin=$work/limit
cc -o "$limit_bin" "$here/limit.c" || exit 2

for src in "$here"/*/*.sh "$here"/../l3/*/*.sh "$here"/../compat/*/*.sh; do
    [ -f "$src" ] || continue
    # The ext cases test bash and psh extensions: their expected files are written by hand or from bash.
    case $src in "$here"/ext/*) continue ;; esac
    base=${src%.sh}
    name=${base#"$here"/}
    shell=$dash_bin
    case $src in
    */../l3/*) shell="$zsh_bin -f" ;;
    */../compat/bash-completion/*) shell=$full_bash ;;
    */../compat/*) shell=$bash_bin ;;
    esac
    if grep -qx "$name" "$here/record-with-yash.txt" 2>/dev/null; then shell=$yash_bin; fi
    rm -rf "$work/run" && mkdir "$work/run"
    (
        cd "$work/run" || exit 1
        # Own cases use $SH for the shell under test. limit.c says why this is not timeout.
        SH=$shell TMP=$work/run env --default-signal=INT,QUIT "$limit_bin" "$limit" $shell "$src" >"$work/out" 2>"$work/err" </dev/null
        echo $? >"$work/status"
    )
    cp "$work/out" "$base.out"
    cp "$work/status" "$base.status"
    if [ -s "$work/err" ]; then : >"$base.stderr"; else rm -f "$base.stderr"; fi
done

# smoosh target list.
: "${PUMICE_SMOOSH_TESTS:?not set (enter nix develop)}"
. "$here/smoosh.sh"
smoosh_setup
: >"$work/ref"
for src in "$PUMICE_SMOOSH_TESTS"/shell/*.test; do
    name=${src##*/}
    name=${name%.test}
    if smoosh_one "$dash_bin" "$name" || smoosh_one "$yash_bin" "$name"; then echo "$name" >>"$work/ref"; fi
done
LC_ALL=C sort "$work/ref" >"$here/smoosh-ref.txt"
