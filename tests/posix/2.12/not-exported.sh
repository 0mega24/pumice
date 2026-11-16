# XCU 2.12: unexported variables do not reach children.
x=1
sh -c 'echo "[$x]"'
