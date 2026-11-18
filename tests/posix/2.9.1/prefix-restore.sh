# XCU 2.9.1.1: the old value comes back after the command.
x=old
x=new sh -c 'echo $x'
echo $x
