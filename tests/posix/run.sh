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
limit_bin=$work/limit
cc -o "$limit_bin" "$here/limit.c" || exit 2
. "$here/smoosh.sh"
jobs=${PSH_POSIX_JOBS:-$(nproc)}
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

# Yash cases that need job control, though they start the shell with no -i or -m: M2 (0020).
yash_m2=" builtins-p.tst:344 "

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
    # A case that starts the shell with -i or -m (an option word that holds i or m) counts for M2
    # (0020); its title gets the prefix "[m2] ", which the counting below reads.
    sed '/^    test_case_name=/{n;s/$/\n    for arg; do case $arg in -[im]*|-[a-z]*[im]*) test_case_name="[m2] $test_case_name"; break ;; esac; done/;}' "$ydir/run-test.sh" > "$ydir/run-test.tagged"
    mv "$ydir/run-test.tagged" "$ydir/run-test.sh"
    chmod u+x "$ydir/run-test.sh"
    for tool in resetsig ptwrap checkfg; do
        cc -o "$ydir/$tool" "$PUMICE_YASH_TESTS/$tool.c" 2>/dev/null || echo "run.sh: cannot build $tool" >&2
    done
    export ydir psh dash_bin
    # A rolling pool: one slow test does not hold back the others.
    for src in "$PUMICE_YASH_TESTS"/*-p.tst; do
        name=${src##*/}
        name=${name%.tst}
        is_skipped yash "$name" && continue
        cp "$src" "$ydir/$name.tst"
        echo "$name"
    done | xargs -P "$jobs" -n 1 "$here/yash-one.sh"
    p1=0 t1=0 p2=0 t2=0
    for src in "$PUMICE_YASH_TESTS"/*-p.tst; do
        name=${src##*/}
        name=${name%.tst}
        is_skipped yash "$name" && continue
        trs=$ydir/$name.trs
        [ -f "$trs" ] || { t1=$((t1 + 1)); continue; }
        # A skip.txt entry "yash <file>:<line>" leaves out one case of a file.
        cases=$(grep -v '^#' "$skip_file" | awk -v n="$name" '$1 == "yash" { split($2, a, ":"); if (a[1] == n) printf "%s ", a[2] }')
        awk -v cases=" $cases" -v f="$name.tst" '{ if (match($0, / [^ ]+\.tst:[0-9]+:/)) { at = substr($0, RSTART + 1, RLENGTH - 2); sub(/^.*:/, "", at); if (index(cases, " " at " ")) next } print }' "$trs" > "$trs.kept"
        # A case that yash itself reports as SKIPPED needs a yash-only feature: it counts nowhere.
        # A case marked as a known failure of yash (-f) that passes is a pass: its text is the
        # POSIX behavior (0020).
        grep '^%%% ERROR\[' "$trs.kept" | grep -v PASSED_UNEXPECTEDLY | sed 's/^%%% /fail: yash /' >&2
        set -- $(awk -v m2cases="$yash_m2" '/^%%% (OK\[|ERROR\[)/ {
                m = ($0 ~ /: \[m2\] /)
                if (match($0, / [^ ]+\.tst:[0-9]+:/) && index(m2cases, substr($0, RSTART, RLENGTH - 1) " ")) m = 1
                t[m]++
                if ($0 ~ /^%%% OK\[|^%%% ERROR\[PASSED_UNEXPECTEDLY/) p[m]++
            } END { print p[0] + 0, t[0] + 0, p[1] + 0, t[1] + 0 }' "$trs.kept")
        p1=$((p1 + $1)) t1=$((t1 + $2)) p2=$((p2 + $3)) t2=$((t2 + $4))
    done
    printf '%s %s %s %s\n' "$p1" "$t1" "$p2" "$t2"
}

# Smoosh target tests that need job control or an interactive shell: they count for M2 (0020).
smoosh_m2=" builtin.jobs builtin.kill.jobs builtin.readonly.assign.interactive sh.monitor.bg sh.monitor.fg "

run_smoosh() {
    smoosh_setup
    spass=0 stotal=0 rpass=0 rtotal=0 r2pass=0 r2total=0
    for src in "$PUMICE_SMOOSH_TESTS"/shell/*.test; do
        name=${src##*/}
        name=${name%.test}
        is_skipped smoosh "$name" && continue
        stotal=$((stotal + 1))
        inref=0 inref2=0
        if grep -qx "$name" "$here/smoosh-ref.txt" 2>/dev/null; then
            case $smoosh_m2 in
            *" $name "*) inref2=1; r2total=$((r2total + 1)) ;;
            *) inref=1; rtotal=$((rtotal + 1)) ;;
            esac
        fi
        if smoosh_one "$psh" "$name"; then
            spass=$((spass + 1))
            rpass=$((rpass + inref))
            r2pass=$((r2pass + inref2))
        else
            echo "fail: smoosh $name" >&2
        fi
    done
    printf '%s %s %s %s %s %s\n' "$spass" "$stotal" "$rpass" "$rtotal" "$r2pass" "$r2total"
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
            "$limit_bin" "$limit" "$psh" "$src" >"$odir/out" 2>"$odir/err" </dev/null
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
    awk -v n="$1" -v p="$2" -v t="$3" 'BEGIN { printf "%-8s %d/%d  %.1f%%\n", n, p, t, (t ? 100 * p / t : 0) }'
}

# PSH_POSIX_SUITES picks the suites to run, for example "own".
suites=${PSH_POSIX_SUITES:-yash smoosh own}
y1p=0 y1t=0 y2p=0 y2t=0 sp=0 st=0 rp=0 rt=0 r2p=0 r2t=0 op=0 ot=0
case " $suites " in *" yash "*) echo "run.sh: yash (jobs $jobs)" >&2; set -- $(run_yash); y1p=$1 y1t=$2 y2p=$3 y2t=$4 ;; esac
case " $suites " in *" smoosh "*) echo "run.sh: smoosh (jobs $jobs)" >&2; set -- $(run_smoosh); sp=$1 st=$2 rp=$3 rt=$4 r2p=$5 r2t=$6 ;; esac
case " $suites " in *" own "*) echo "run.sh: own (jobs $jobs)" >&2; set -- $(run_own); op=$1 ot=$2 ;; esac

line yash-m1 "$y1p" "$y1t"
line yash-m2 "$y2p" "$y2t"
line smoosh "$sp" "$st"
line target "$rp" "$rt"
line target-m2 "$r2p" "$r2t"
line own "$op" "$ot"
line total $((y1p + y2p + sp + op)) $((y1t + y2t + st + ot))

# The M1 exit check (0020): yash-m1, the smoosh target and own at 100%.
[ "$y1p" -eq "$y1t" ] && [ "$rp" -eq "$rt" ] && [ "$op" -eq "$ot" ]
