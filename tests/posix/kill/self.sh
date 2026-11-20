# kill: a signal to the shell runs its trap before the next command.
trap 'echo usr1' USR1
trap 'echo usr2' USR2
kill -USR1 $$; echo after1
kill -s USR2 $$; echo after2
kill -s usr1 $$; echo after3
kill -SIGUSR1 $$ 2>/dev/null; echo after4 $?
kill -10 $$; echo after5
kill -0 $$; echo "zero $?"
kill -s 0 $$; echo "s zero $?"
kill -sUSR2 $$; echo after6
