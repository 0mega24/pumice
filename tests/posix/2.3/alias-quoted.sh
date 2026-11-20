# XCU 2.3.1: a quoted word is not substituted.
alias ll='echo sub'
'll' x 2>/dev/null
echo $?
\ll y 2>/dev/null
echo $?
ll z
