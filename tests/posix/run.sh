#!/bin/sh
# Runs the yash, smoosh and own POSIX suites against one shell and prints a pass rate for each.
# Usage: tests/posix/run.sh <shell>   (run it with dash)
# Needs PUMICE_YASH_TESTS and PUMICE_SMOOSH_TESTS, and cc and timeout.

set -u

here=$(cd "$(dirname "$0")" && pwd)
psh=${1:?usage: run.sh <shell>}
case $psh in
/*) ;;
*/*) psh=$(cd "$(dirname "$psh")" && pwd)/${psh##*/} ;;
*) psh=$(command -v -- "$psh") || { echo "run.sh: shell not found: $1" >&2; exit 2; } ;;
esac
[ -x "$psh" ] || { echo "run.sh: not executable: $psh" >&2; exit 2; }
: "${PUMICE_YASH_TESTS:?not set (enter nix develop)}"
: "${PUMICE_SMOOSH_TESTS:?not set (enter nix develop)}"

work=$(mktemp -d "${TMPDIR:-/tmp}/psh-posix.XXXXXX") || exit 2
trap 'chmod -R u+rwx "$work" 2>/dev/null; rm -rf "$work"' EXIT
trap 'exit 130' INT TERM

limit=10
# Tests that start "sh" get dash, so the result does not depend on what the host calls sh.
mkdir "$work/bin"
dash_bin=$(command -v dash) || { echo "run.sh: dash not found" >&2; exit 2; }
ln -s "$dash_bin" "$work/bin/sh"
PATH=$work/bin:$PATH
export PATH
cc -o "$work/limit" "$here/limit.c" || exit 2
jobs=${PSH_POSIX_JOBS:-8}
skip_file=$here/skip.txt

# $1 = suite, $2 = test name
is_skipped() {
    [ -f "$skip_file" ] || return 1
    grep -v '^#' "$skip_file" | awk -v s="$1" -v t="$2" '$1 == s && $2 == t { f = 1 } END { exit !f }'
}

# Prints "pass total".
report_counts() {
    printf '%s %s\n' "$1" "$2"
}

# $1 = test name; the test file is already in $ydir.
yash_one() (
    cd "$ydir" || exit 1
    tst=$1.tst
    set -- ./resetsig "$dash_bin" ./run-test.sh "$psh" "$tst"
    if grep -q %REQUIRETTY% "$tst"; then
        if ./ptwrap ./checkfg 2>/dev/null; then set -- ./ptwrap "$@"; fi
    fi
    timeout --foreground -k 2 900 "$@" </dev/null >/dev/null 2>&1
)

run_yash() {
    ydir=$work/yash
    mkdir "$ydir"
    cp "$PUMICE_YASH_TESTS"/run-test.sh "$PUMICE_YASH_TESTS"/signal.sh "$PUMICE_YASH_TESTS"/test-y.sh \
        "$PUMICE_YASH_TESTS"/enqueue.sh "$ydir"/
    chmod u+w "$ydir"/*
    # Every test case runs under a time limit. The limit wraps the shell under test; it keeps the
    # name of the symlink, so tests that run the shell as "sh" still do.
    sed 's|^\([[:space:]]*\)exec "\$testee" "\$@"$|\1exec '"$work"'/limit '"$limit"' "$testee" "$@"|' "$ydir/run-test.sh" > "$ydir/run-test.limited"
    mv "$ydir/run-test.limited" "$ydir/run-test.sh"
    for tool in resetsig ptwrap checkfg; do
        cc -o "$ydir/$tool" "$PUMICE_YASH_TESTS/$tool.c" 2>/dev/null || echo "run.sh: cannot build $tool" >&2
    done
    running=0
    for src in "$PUMICE_YASH_TESTS"/*-p.tst; do
        name=${src##*/}
        name=${name%.tst}
        is_skipped yash "$name" && continue
        cp "$src" "$ydir/$name.tst"
        yash_one "$name" &
        running=$((running + 1))
        if [ "$running" -ge "$jobs" ]; then wait; running=0; fi
    done
    wait
    ypass=0 ytotal=0
    for src in "$PUMICE_YASH_TESTS"/*-p.tst; do
        name=${src##*/}
        name=${name%.tst}
        is_skipped yash "$name" && continue
        trs=$ydir/$name.trs
        [ -f "$trs" ] || { ytotal=$((ytotal + 1)); continue; }
        ok=$(grep -c '^%%% OK\[' "$trs")
        bad=$(grep -c '^%%% ERROR\[' "$trs")
        skipped=$(grep -c '^%%% SKIPPED:' "$trs")
        grep '^%%% ERROR\[\|^%%% SKIPPED:' "$trs" | sed 's/^%%% /fail: yash /' >&2
        ypass=$((ypass + ok))
        ytotal=$((ytotal + ok + bad + skipped))
    done
    report_counts "$ypass" "$ytotal"
}

run_smoosh() {
    sdir=$work/smoosh
    mkdir "$sdir"
    for tool in fds argv getenv readdir; do
        cc -o "$sdir/$tool" "$PUMICE_SMOOSH_TESTS/util/$tool.c" 2>/dev/null || echo "run.sh: cannot build $tool" >&2
    done
    cp "$PUMICE_SMOOSH_TESTS"/util/var.sh "$sdir"/ 2>/dev/null
    spass=0 stotal=0
    TEST_UTIL=$sdir TEST_SHELL=$psh
    export TEST_UTIL TEST_SHELL
    for src in "$PUMICE_SMOOSH_TESTS"/shell/*.test; do
        name=${src##*/}
        name=${name%.test}
        is_skipped smoosh "$name" && continue
        stotal=$((stotal + 1))
        base=${src%.test}
        want_ec=0
        [ -s "$base.ec" ] && want_ec=$(cat "$base.ec")
        tdir=$sdir/run.$stotal
        mkdir "$tdir"
        (
            cd "$tdir" || exit 1
            "$work/limit" "$limit" "$psh" "$src" >"$sdir/out" 2>"$sdir/err" </dev/null
            echo $? >"$sdir/ec"
        )
        rm -rf "$tdir"
        got_ec=$(cat "$sdir/ec")
        good=1
        [ "$got_ec" = "$want_ec" ] || good=0
        if [ -f "$base.out" ]; then cmp -s "$base.out" "$sdir/out" || good=0; fi
        if [ -f "$base.err" ]; then cmp -s "$base.err" "$sdir/err" || good=0; fi
        [ "$good" -eq 1 ] || echo "fail: smoosh $name" >&2
        spass=$((spass + good))
    done
    report_counts "$spass" "$stotal"
}

run_own() {
    odir=$work/own
    mkdir "$odir"
    opass=0 ototal=0
    for src in "$here"/*/*.sh; do
        [ -f "$src" ] || continue
        base=${src%.sh}
        name=${base#"$here"/}
        is_skipped own "$name" && continue
        ototal=$((ototal + 1))
        want_ec=$(cat "$base.status" 2>/dev/null) || continue
        rm -rf "$odir/run"
        mkdir "$odir/run"
        (
            cd "$odir/run" || exit 1
            "$work/limit" "$limit" "$psh" "$src" >"$odir/out" 2>"$odir/err" </dev/null
            echo $? >"$odir/ec"
        )
        good=1
        [ "$(cat "$odir/ec")" = "$want_ec" ] || good=0
        cmp -s "$base.out" "$odir/out" || good=0
        if [ -f "$base.stderr" ] && [ ! -s "$odir/err" ]; then good=0; fi
        [ "$good" -eq 1 ] || echo "fail: own $name" >&2
        opass=$((opass + good))
    done
    report_counts "$opass" "$ototal"
}

line() {
    awk -v n="$1" -v p="$2" -v t="$3" 'BEGIN { printf "%-7s %d/%d  %.1f%%\n", n, p, t, (t ? 100 * p / t : 0) }'
}

# PSH_POSIX_SUITES picks the suites to run, for example "own".
suites=${PSH_POSIX_SUITES:-yash smoosh own}
yp=0 yt=0 sp=0 st=0 op=0 ot=0
case " $suites " in *" yash "*) set -- $(run_yash); yp=$1 yt=$2 ;; esac
case " $suites " in *" smoosh "*) set -- $(run_smoosh); sp=$1 st=$2 ;; esac
case " $suites " in *" own "*) set -- $(run_own); op=$1 ot=$2 ;; esac

line yash "$yp" "$yt"
line smoosh "$sp" "$st"
line own "$op" "$ot"
line total $((yp + sp + op)) $((yt + st + ot))

[ "$yp" -eq "$yt" ] && [ "$sp" -eq "$st" ] && [ "$op" -eq "$ot" ]
