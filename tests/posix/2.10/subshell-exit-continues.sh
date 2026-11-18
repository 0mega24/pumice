# XCU 2.10: a subshell exit does not exit the shell.
(exit 3); echo after
(echo in; exit 1) || echo failed
