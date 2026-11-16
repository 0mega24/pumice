# XCU 2.9.3: & starts an asynchronous list; wait gets its status.
sh -c 'exit 5' &
wait $!
echo $?
