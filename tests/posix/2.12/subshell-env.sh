# XCU 2.12: a subshell change does not reach the parent.
x=1
(x=2; cd /)
echo $x
