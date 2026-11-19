# XCU 2.9.5: the positional parameters come back after a call, also after return and exit in a subshell.
f() { return 1; }
g() { (exit 3); }
h() { set -- z; }
set -- x y
f p; g q; h
echo $# $1 $2
