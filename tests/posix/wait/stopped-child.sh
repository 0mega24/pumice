# wait waits until the process ends, also through a stop, when job control is off (XCU wait).
sh -c 'kill -STOP $$; exit 7' &
p=$!
(while kill -CONT "$p" 2>/dev/null; do sleep 0.1; done) &
wait "$p"
echo "status $?"
wait
