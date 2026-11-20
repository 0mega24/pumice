# Sourced by run.sh and record.sh: the one rule that decides if a smoosh test passes.
# Needs $work (scratch folder), $limit_bin (tests/posix/limit.c, built) and $limit (seconds).

# Builds the helper programs of the smoosh tests into $work/smoosh.
smoosh_setup() {
    sdir=$work/smoosh
    mkdir "$sdir"
    for tool in fds argv getenv readdir; do
        cc -o "$sdir/$tool" "$PUMICE_SMOOSH_TESTS/util/$tool.c" 2>/dev/null || echo "smoosh.sh: cannot build $tool" >&2
    done
    cp "$PUMICE_SMOOSH_TESTS"/util/var.sh "$sdir"/ 2>/dev/null
    TEST_UTIL=$sdir
    export TEST_UTIL
    # Tests run $TEST_SHELL unquoted with IFS set to digits and letters; a bare name that has none
    # of them (not a path) stays one word.
    mkdir "$sdir/shells"
    PATH=$sdir/shells:$PATH
    export PATH
}

# $1 = shell, $2 = test name. Returns 0 when the shell, run under the name "tsut", gives the
# expected output and exit status.
smoosh_one() {
    src=$PUMICE_SMOOSH_TESTS/shell/$2.test
    base=${src%.test}
    want_ec=0
    [ -s "$base.ec" ] && want_ec=$(cat "$base.ec")
    tdir=$sdir/run
    rm -rf "$tdir"
    mkdir "$tdir"
    (
        cd "$tdir" || exit 1
        ln -sf "$1" "$sdir/shells/tsut"
        TEST_SHELL=tsut
        export TEST_SHELL
        "$limit_bin" "$limit" "$1" "$src" >"$sdir/out" 2>"$sdir/err" </dev/null
        echo $? >"$sdir/ec"
    )
    rm -rf "$tdir"
    [ "$(cat "$sdir/ec")" = "$want_ec" ] || return 1
    if [ -f "$base.out" ]; then cmp -s "$base.out" "$sdir/out" || return 1; fi
    if [ -f "$base.err" ]; then cmp -s "$base.err" "$sdir/err" || return 1; fi
    return 0
}
