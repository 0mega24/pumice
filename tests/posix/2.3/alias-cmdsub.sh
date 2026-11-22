# XCU 2.3.1, 2.6.3: an alias defined by an earlier command applies inside a command substitution.
alias say='echo said'
x=$(say one); echo "$x"
echo "start $(say two) end"
