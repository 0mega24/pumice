# XCU 2.8.1: a syntax error in a file that . reads ends a non-interactive shell. dash goes on here.
echo 'echo before; if' >bad
. ./bad
echo survived
