# wait: a child that a signal ended gives 128 plus the signal number. A subshell resets a caught
# signal, so the TERM below ends it. The shell opens the fifo for writing only when the subshell
# has opened it for reading, which is after the subshell reset its signals.
mkfifo f
trap 'echo caught' TERM
( read x <f ) >/dev/null 2>&1 &
p=$!
exec 3>f
kill -TERM $p
wait $p 2>/dev/null; echo "term $?"
exec 3>&-
sh -c 'kill -9 $$' >/dev/null 2>&1 &
wait $! 2>/dev/null; echo "kill $?"
