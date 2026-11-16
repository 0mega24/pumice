# XCU 2.14: shift removes leading parameters.
set -- a b c
shift 2
echo $1
