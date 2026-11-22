# XCU 2.9.1: a redirection of a built-in happens before its assignments expand.
rm -f f2
a=$(cat f2 2>/dev/null) 3>|$(echo f2) true
test -f f2 && echo created
