# XCU kill: a fault signal that kill sends to a shell ends it (its own path in /proc runs it again).
# No core files: a slow core handler (systemd-coredump) would hold the case past its time limit.
ulimit -c 0
sh=$(readlink /proc/$$/exe)
"$sh" -c 'kill -s BUS $$' 2>/dev/null
echo $?
"$sh" -c 'kill -s SEGV $$' 2>/dev/null
echo $?
