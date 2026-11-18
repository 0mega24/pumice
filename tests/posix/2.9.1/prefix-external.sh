# XCU 2.9.1.1: an assignment before an external command is only in its environment.
x=1 sh -c 'echo $x'
echo "[$x]"
