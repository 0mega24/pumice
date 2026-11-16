# XCU 2.9.5: a function has its own positional parameters.
f() { echo $# $1; }
set -- x
f a b
echo $1
