# XCU 2.6.3: a substitution in the middle of an assignment value.
x=a$(echo b)c`echo d`e
echo $x
