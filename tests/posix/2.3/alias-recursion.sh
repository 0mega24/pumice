# XCU 2.3.1: an alias is not substituted inside its own value.
alias echo='echo A'
echo b
alias a=b b=a
a 2>/dev/null
echo $?
