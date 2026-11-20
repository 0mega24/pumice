# XCU 2.12: a subshell resets caught signals to the default and keeps ignored ones.
trap 'echo parent' USR1
trap '' USR2
(trap; kill -s USR2 $$; echo sub)
trap 'echo sub exit' EXIT
(trap 'echo own exit' EXIT; echo in)
