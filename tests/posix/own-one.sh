#!/bin/sh
# Runs one own test case for run.sh (through xargs -P). $1 = tests/posix folder, $2 = case name.
# Prints "ok <name>" or "fail <name>"; a case with no .status file prints "skip <name>" (counted,
# not passed). Needs odir, psh, limit_bin, limit from the environment.
base=$1/$2
src=$base.sh
. "${0%/*}/reap.sh"
want_ec=$(cat "$base.status" 2>/dev/null) || { echo "skip $2"; exit 0; }
run=$odir/run.$(echo "$2" | tr / _)
rm -rf "$run"
mkdir "$run"
(
    cd "$run" || exit 1
    # A harness in the background of a script has SIGINT and SIGQUIT ignored, and a shell can not
    # trap or reset a signal that was ignored at its start (XCU 2.14).
    env --default-signal=INT,QUIT PSH_POSIX_CASE="$odir/$2" TMP="$run" "$limit_bin" "$limit" "$psh" "$src" >"$run.out" 2>"$run.err" </dev/null
    echo $? >"$run.ec"
)
reap "$odir/$2"
good=1
[ "$(cat "$run.ec")" = "$want_ec" ] || good=0
cmp -s "$base.out" "$run.out" || good=0
if [ -f "$base.stderr" ] && [ ! -s "$run.err" ]; then good=0; fi
rm -rf "$run"
if [ "$good" -eq 1 ]; then echo "ok $2"; else echo "fail $2"; fi
