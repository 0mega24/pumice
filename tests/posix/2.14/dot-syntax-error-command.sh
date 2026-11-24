# XCU 2.8.1: command does not stop the exit on a syntax error in a file that . reads. dash goes on.
echo 'echo before; if' >bad
command . ./bad
echo survived
