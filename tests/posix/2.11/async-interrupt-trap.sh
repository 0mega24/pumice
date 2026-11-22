# XCU 2.9.3.1, 2.14 trap: an asynchronous list ignores SIGINT only until it sets a trap; the list
# can reset the signal or catch it.
{ sh -c 'kill -s INT $PPID'; echo ignored; } & wait $!; echo "keep $?"
{ trap - INT; sh -c 'kill -s INT $PPID'; echo not printed; } & wait $!; echo "clear $?"
{ trap 'echo trapped' INT; sh -c 'kill -s INT $PPID'; echo after; } & wait $!; echo "command $?"
