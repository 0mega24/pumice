# XCU 2.8.1: a syntax error in the text of eval ends the shell; with command it does not.
command eval 'if'
echo "command=$?"
eval '('
echo not reached
