# XCU 2.14: export of a name with no value leaves it unset, so it is not in the environment.
export x
set | grep '^x='
sh -c 'echo "[$x]"'
export -p | grep -E '^export x$'
