# XCU 2.9.5: $# and $@ inside a call are the arguments.
f() { echo $# "$@"; }
f a "b c" d
f
