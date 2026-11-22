# XCU 2.9.3.1: $! of an asynchronous pipeline is the process ID of its last command.
echo 'echo $$ >pid.out' >showpid.sh
true | sh showpid.sh &
last=$!
wait $last
[ "$last" = "$(cat pid.out)" ] && echo same
