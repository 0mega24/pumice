# XCU 2.6.3: a substitution gives the command name and its arguments.
$(echo echo) $(echo a b) "$(echo c d)"
x=$(echo echo hi)
$x
