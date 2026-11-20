# XCU 2.8.2: a command that a signal ends gives 128 plus the signal number.
{ sh -c 'kill -s TERM $$'; } 2>/dev/null; echo $?
{ sh -c 'kill -s KILL $$'; } 2>/dev/null; echo $?
sh -c 'exit 3'; echo $?
