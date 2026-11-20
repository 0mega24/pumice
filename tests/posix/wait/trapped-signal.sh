# wait: a trapped signal stops wait with 128 plus its number, and its trap runs first. The child
# sends the signal again and again until a file exists, so one signal arrives while wait waits;
# there is no timer. The child stops when the shell is gone, so a broken shell does not hang.
trap 'got=1' USR1
( while [ ! -e stop ] && kill -s USR1 $$; do :; done ) >/dev/null 2>&1 &
p=$!
wait $p; echo "interrupted $?"
echo "trap ran: $got"
trap '' USR1
: >stop
wait $p; echo "finished $?"
wait; echo "all $?"
