# XCU 2.14: set -- with no operands clears the positional parameters.
set a b
set --
echo $#
