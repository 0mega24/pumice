#!/bin/sh
# Runs the yash, smoosh and own POSIX suites against one shell and prints a pass rate for each. The
# suites l2 (Oils, bash; a rate for each slice), l3 (own, zsh) and compat (nvm, sdkman, conda, asdf; bash) run
# only when named.
# Usage: tests/posix/run.sh <shell>   (run it with dash)
# Needs PUMICE_YASH_TESTS and PUMICE_SMOOSH_TESTS (and PUMICE_OILS_TESTS for l2), and cc and timeout.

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

# Script mode reads ~/.pshrc (0003): the cases must not read the real one.
mkdir "$work/home"
HOME=$work/home
export HOME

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
# Own cases and the L2 and L3 cases use $SH for the shell under test.
SH=$psh
export SH

# $1 = suite, $2 = test name
is_skipped() {
    [ -f "$skip_file" ] || return 1
    grep -hv '^#' "$skip_file" "$here/../l2/skip.txt" | awk -v s="$1" -v t="$2" '$1 == s && $2 == t { f = 1 } END { exit !f }'
}

# Prints "pass total".
report_counts() {
    printf '%s %s\n' "$1" "$2"
}

# Yash cases that need job control, though they start the shell with no -i or -m: M2 (0020).
yash_m2=" builtins-p.tst:344 "

# Yash files whose cases all start the shell with -i or -m: M2 (0020). They run only when the suites
# hold "m2"; the slowest take minutes.
yash_m2_files="
    job-p sigstop3-p sigstop7-p sigcont3-p
    sigcont4-p sigcont5-p sigcont6-p sigcont7-p sigcont8-p sighup3-p
    sighup4-p sighup5-p sighup6-p sighup7-p sighup8-p sigint3-p
    sigint4-p sigint5-p sigint6-p sigint7-p sigint8-p sigquit3-p
    sigquit4-p sigquit5-p sigquit6-p sigquit7-p sigquit8-p sigterm3-p
    sigterm4-p sigterm5-p sigterm6-p sigterm7-p sigterm8-p sigurg3-p
    sigurg4-p sigurg5-p sigurg6-p sigurg7-p sigurg8-p sigtstp3-p
    sigtstp4-p sigtstp7-p sigtstp8-p sigttin3-p sigttin4-p sigttin7-p
    sigttin8-p sigttou3-p sigttou4-p sigttou7-p sigttou8-p
"

# Prints the names of the yash files to run.
yash_files() {
    for src in "$PUMICE_YASH_TESTS"/*-p.tst; do
        name=${src##*/}
        name=${name%.tst}
        case " $suites " in *" m2 "*) ;; *) case " $(echo $yash_m2_files) " in *" $name "*) continue ;; esac ;; esac
        is_skipped yash "$name" || echo "$name"
    done
}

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
    yash_files | while read -r name; do
        # bg-p and fg-p hold one M1 case; their -m cases wait for the time limit, so without m2 they
        # are blanked (line numbers stay the same).
        case " $suites " in *" m2 "*) cut=0 ;; *) cut=1 ;; esac
        case $name in
        bg-p | fg-p) [ "$cut" = 1 ] && { awk '/^test_[a-zA-Z]+ .* -m$/ { cut = 1 } cut { if (/^__END__$/) cut = 0; print ""; next } { print }' "$PUMICE_YASH_TESTS/$name.tst" >"$ydir/$name.tst"; echo "$name"; continue; } ;;
        esac
        cp "$PUMICE_YASH_TESTS/$name.tst" "$ydir/$name.tst"
        echo "$name"
    done | xargs -P "$jobs" -n 1 "$here/yash-one.sh"
    p1=0 t1=0 p2=0 t2=0
    for name in $(yash_files); do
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
    ln -s "$psh" "$sdir/shells/tsut"
    export here psh work limit_bin limit sdir TEST_UTIL PUMICE_SMOOSH_TESTS
    # The cases run in a rolling pool; each prints "ok <name>" or "fail <name>".
    for src in "$PUMICE_SMOOSH_TESTS"/shell/*.test; do
        name=${src##*/}
        name=${name%.test}
        is_skipped smoosh "$name" || echo "$name"
    done | xargs -P "$jobs" -n 1 sh -c '. "$here/smoosh.sh"; if smoosh_one "$psh" "$1"; then echo "ok $1"; else echo "fail $1"; fi' _ >"$work/smoosh.res"
    # A case that depends on free process IDs (kill -s 0 $(($$+5))) can fail when the pool runs; the
    # failures run once more, one at a time.
    for name in $(sed -n 's/^fail //p' "$work/smoosh.res"); do
        if smoosh_one "$psh" "$name"; then echo "ok $name" >>"$work/smoosh.res"; fi
    done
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
        if grep -qx "ok $name" "$work/smoosh.res"; then
            spass=$((spass + 1))
            rpass=$((rpass + inref))
            r2pass=$((r2pass + inref2))
        else
            echo "fail: smoosh $name" >&2
        fi
    done
    printf '%s %s %s %s %s %s\n' "$spass" "$stotal" "$rpass" "$rtotal" "$r2pass" "$r2total"
}

# $1 = folder with the cases (NAME/N.sh, .out, .status), $2 = suite. Prints "pass total"; the result
# of each case is in $work/<suite>/res.
run_cases() {
    odir=$work/$2
    mkdir "$odir"
    export odir psh limit_bin limit
    for src in "$1"/*/*.sh; do
        [ -f "$src" ] || continue
        name=${src#"$1"/}
        name=${name%.sh}
        is_skipped "$2" "$name" && continue
        echo "$name"
    done | xargs -P "$jobs" -n 1 "$here/own-one.sh" "$1" >"$odir/res"
    report_counts "$(grep -c '^ok ' "$odir/res")" "$(wc -l <"$odir/res")"
}

# $1 = suite: lists the failed cases.
show_fails() {
    grep '^fail ' "$work/$1/res" | sed "s/^fail /fail: $1 /" | sort >&2
}

run_own() {
    set -- $(run_cases "$here" own)
    show_fails own
    report_counts "$1" "$2"
}

run_l3() {
    set -- $(run_cases "$here/../l3" l3)
    show_fails l3
    report_counts "$1" "$2"
}

run_compat() {
    set -- $(run_cases "$here/../compat" compat)
    show_fails compat
    report_counts "$1" "$2"
}

# Splits the target files of the Oils suite into cases and runs them. Prints "slice pass total" for
# each slice. PSH_POSIX_PASSLIST=file writes the names of the passing cases there.
run_l2() {
    : "${PUMICE_OILS_TESTS:?not set (enter nix develop)}"
    # What the Oils runner gives its cases: the helper programs and REPO_ROOT (TMP: own-one.sh).
    PATH=$here/../l2/bin:$PATH REPO_ROOT=${PUMICE_OILS_TESTS%/*}
    export REPO_ROOT
    cdir=$work/l2cases
    mkdir "$cdir"
    while read -r slice file; do
        case $slice in '#'* | '') continue ;; esac
        mkdir "$cdir/$file"
        LC_ALL=C awk -v out="$cdir/$file" -f "$here/../l2/split.awk" "$PUMICE_OILS_TESTS/$file.test.sh" || echo "run.sh: cannot split $file" >&2
    done <"$here/../l2/targets.txt"
    run_cases "$cdir" l2 >/dev/null
    awk 'NR == FNR { if ($1 !~ /^#/ && NF) slice[$2] = $1; next }
        { split($2, a, "/"); s = slice[a[1]]; t[s]++; if ($1 == "ok") p[s]++ }
        END { for (s in t) print s, p[s] + 0, t[s] }' "$here/../l2/targets.txt" "$work/l2/res" | sort
    if [ -n "${PSH_POSIX_PASSLIST:-}" ]; then sed -n 's/^ok //p' "$work/l2/res" | LC_ALL=C sort >"$PSH_POSIX_PASSLIST"; fi
}

line() {
    awk -v n="$1" -v p="$2" -v t="$3" 'BEGIN { printf "%-8s %d/%d  %.1f%%\n", n, p, t, (t ? 100 * p / t : 0) }'
}

# PSH_POSIX_SUITES picks the suites to run, for example "own"; "m2" adds the M2 yash files.
suites=${PSH_POSIX_SUITES:-yash smoosh own}
y1p=0 y1t=0 y2p=0 y2t=0 sp=0 st=0 rp=0 rt=0 r2p=0 r2t=0 op=0 ot=0 l3p=0 l3t=0 cp=0 ct=0
case " $suites " in *" yash "*) echo "run.sh: yash (jobs $jobs)" >&2; set -- $(run_yash); y1p=$1 y1t=$2 y2p=$3 y2t=$4 ;; esac
case " $suites " in *" smoosh "*) echo "run.sh: smoosh (jobs $jobs)" >&2; set -- $(run_smoosh); sp=$1 st=$2 rp=$3 rt=$4 r2p=$5 r2t=$6 ;; esac
case " $suites " in *" own "*) echo "run.sh: own (jobs $jobs)" >&2; set -- $(run_own); op=$1 ot=$2 ;; esac
case " $suites " in *" l3 "*) echo "run.sh: l3 (jobs $jobs)" >&2; set -- $(run_l3); l3p=$1 l3t=$2 ;; esac
case " $suites " in *" compat "*) echo "run.sh: compat (jobs $jobs)" >&2; set -- $(run_compat); cp=$1 ct=$2 ;; esac
case " $suites " in *" l2 "*) echo "run.sh: l2 (jobs $jobs)" >&2; l2rates=$(run_l2) ;; esac

line yash-m1 "$y1p" "$y1t"
case " $suites " in
*" m2 "*) line yash-m2 "$y2p" "$y2t" ;;
*) y2p=0 y2t=0; echo "yash-m2  not run (the M2 files; add m2 to PSH_POSIX_SUITES)" ;;
esac
line smoosh "$sp" "$st"
line target "$rp" "$rt"
line target-m2 "$r2p" "$r2t"
line own "$op" "$ot"
case " $suites " in *" l3 "*) line l3 "$l3p" "$l3t" ;; esac
case " $suites " in *" compat "*) line compat "$cp" "$ct" ;; esac
case " $suites " in *" l2 "*) echo "$l2rates" | while read -r slice p t; do line "l2-$slice" "$p" "$t"; done ;; esac
line total $((y1p + y2p + sp + op)) $((y1t + y2t + st + ot))

# The M1 exit check (0020): yash-m1, the smoosh target and own at 100%.
[ "$y1p" -eq "$y1t" ] && [ "$rp" -eq "$rt" ] && [ "$op" -eq "$ot" ] && [ "$l3p" -eq "$l3t" ] && [ "$cp" -eq "$ct" ]
