# XCU 2.5.3: a variable set in the shell is not exported until export.
x=1
sh -c 'echo "[$x]"'
export x
sh -c 'echo "[$x]"'
