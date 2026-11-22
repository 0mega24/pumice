# XCU 2.12: trap with no operand in a subshell lists the traps of the shell, until the subshell sets its own.
trap 'echo bye' EXIT
(trap)
(trap 'echo so long' EXIT; trap)
(trap)
