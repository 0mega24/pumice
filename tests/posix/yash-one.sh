#!/bin/sh
# Runs one yash test case for run.sh (through xargs -P). $1 = test name; the test file is already in
# $ydir. Needs ydir, psh, dash_bin from the environment.
cd "$ydir" || exit 1
tst=$1.tst
set -- ./resetsig "$dash_bin" ./run-test.sh "$psh" "$tst"
if grep -q %REQUIRETTY% "$tst"; then
    if ./ptwrap ./checkfg 2>/dev/null; then set -- ./ptwrap "$@"; fi
fi
start=$(date +%s)
. "${0%/*}/reap.sh"
env PSH_POSIX_CASE="$ydir/$tst" timeout --foreground -k 2 900 "$@" </dev/null >/dev/null 2>&1
rc=$?
reap "$ydir/$tst"
# Tells which tests hold the run up; 124 is the timeout.
took=$(($(date +%s) - start))
[ "$took" -lt 20 ] || echo "slow: yash $tst ${took}s exit $rc" >&2
exit 0
