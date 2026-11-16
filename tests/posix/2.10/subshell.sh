# XCU 2.9.4.1: ( ) runs in a subshell.
x=1
(x=2; echo $x)
echo $x
