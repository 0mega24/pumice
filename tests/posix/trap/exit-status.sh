# trap: the EXIT action sees the exit status in $?; its own commands do not change it.
trap 'echo "status $?"; false' EXIT
(exit 3)
