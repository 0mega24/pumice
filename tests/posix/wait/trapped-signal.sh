# wait: a trapped signal stops wait with 128 plus its number, and its trap runs first. The child
# blocks on a fifo, not on a timer, and is still running afterwards.
trap 'echo trapped' USR1
mkfifo f
cat f >/dev/null &
p=$!
( sleep 1; kill -USR1 $$ ) &
wait $p; echo "interrupted $?"
echo go >f
wait $p; echo "finished $?"
wait; echo "all $?"
