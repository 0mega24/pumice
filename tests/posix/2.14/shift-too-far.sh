# XCU 2.14: shift past the last parameter is an error that ends the shell with 2.
set a b
shift 3
echo not reached
