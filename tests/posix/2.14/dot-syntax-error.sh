# XCU 2.8.1: a syntax error in a file that . reads ends the shell; with command it does not.
echo 'echo before; if' >bad
command . ./bad
echo "command=$?"
. ./bad
echo not reached
