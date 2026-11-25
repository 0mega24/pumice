# `$(<fifo)` waits for a writer and SIGINT stops it, as for `$(cat fifo)`. The output is that of bash.
cd "$TMP" || exit 1
mkfifo p
(sleep 0.2; echo hi >p) &
x=$(<p); echo "[$x]"
wait
timeout -s INT -k 3 1 "$SH" -c 'trap "echo got; exit 3" INT; x=$(<p); echo not' 2>/dev/null
echo "status $?"
