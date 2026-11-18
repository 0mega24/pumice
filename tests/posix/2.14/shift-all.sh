# XCU 2.14: shift by the count of parameters leaves none; shift 0 changes nothing.
set a b
shift 0
echo $#
shift 2
echo $#
