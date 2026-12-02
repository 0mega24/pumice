# `wait` with no operand waits for process substitutions; a trapped signal that stops a wait for one
exec 2>&1
# leaves it for the next `wait`.
: <(sleep 0.2; echo finished >&2); wait; echo after
trap : USR1
: <(sleep 0.3; exit 7); p=$!
(sleep 0.1; kill -USR1 $$) &
wait $p; echo $?
wait $p; echo $?
