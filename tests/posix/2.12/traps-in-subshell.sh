# XCU 2.12: a subshell resets caught signals to the default and keeps ignored ones.
trap 'echo parent' USR1
trap '' USR2
(trap; kill -s USR2 $$; echo sub)
trap 'echo sub exit' EXIT
(trap 'echo own exit' EXIT; echo in)
# The inner subshell gets the default action for USR1 and ends; dash reports the signal on the
# standard error of the outer subshell.
(
    exec 2>/dev/null
    (sh -c 'echo $PPID' >pid; read -r self <pid; kill -s USR1 "$self"; echo not reached)
    echo "subshell $?"
)
