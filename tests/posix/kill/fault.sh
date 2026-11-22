# XCU kill: a fault signal that kill sends to a shell ends it (its own path in /proc runs it again).
sh=$(readlink /proc/$$/exe)
"$sh" -c 'kill -s BUS $$' 2>/dev/null
echo $?
"$sh" -c 'kill -s SEGV $$' 2>/dev/null
echo $?
