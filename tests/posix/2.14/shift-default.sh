# XCU 2.14: shift with no operand removes one parameter.
set a b c
shift
echo $# $1
