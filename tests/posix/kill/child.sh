# kill: the default signal is TERM; each option form sends the signal to a child. The children
# do not hold the output open, so a broken kill fails the case and does not hang its reader.
mkfifo f
for opt in "" -TERM "-s TERM" -sTERM -15 "-s 15" -KILL -9 -s\ KILL; do
    cat f >/dev/null 2>&1 &
    p=$!
    kill $opt $p
    wait $p 2>/dev/null; echo "[$opt] $?"
done
cat f >/dev/null 2>&1 &
p=$!
kill -0 $p $p; echo "zero $?"
kill -HUP $p; echo "hup $?"
wait $p 2>/dev/null; echo "hup status $?"
