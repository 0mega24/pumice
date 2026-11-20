# trap: exit in a signal action ends the shell; the EXIT trap runs once, with $? of that exit.
trap 'echo "exit trap $?"' EXIT
trap 'echo usr1; exit 4' USR1
kill -s USR1 $$
echo not reached
