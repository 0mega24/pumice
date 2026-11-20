# kill: the default signal is TERM; each option form sends the signal to a child.
mkfifo f
for opt in "" -TERM "-s TERM" -sTERM -15 "-s 15" -KILL -9 -s\ KILL; do
    cat f >/dev/null &
    p=$!
    kill $opt $p
    wait $p 2>/dev/null; echo "[$opt] $?"
done
cat f >/dev/null &
p=$!
kill -0 $p $p; echo "zero $?"
kill -HUP $p; echo "hup $?"
wait $p 2>/dev/null; echo "hup status $?"
