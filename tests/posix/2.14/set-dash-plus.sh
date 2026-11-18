# XCU 2.14: "set -" and "set +" end the options; with no operand after them they keep $@.
set a b
set -
echo $# "$1"
set +
echo $# "$1"
set + c
echo $# "$1"
set - -u
echo "$1"
