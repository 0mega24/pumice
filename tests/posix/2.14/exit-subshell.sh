# XCU 2.14 exit: in a subshell it ends only the subshell.
(exit 3) || echo failed
echo after
