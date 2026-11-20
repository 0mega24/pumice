# XCU test: `test` and `[` are built in, so they run with an empty PATH.
PATH=/nonexistent
test 1 = 1 || exit 11
[ 1 = 1 ] || exit 12
test 1 = 2 && exit 13
[ 1 = 2 ] && exit 14
exit 0
