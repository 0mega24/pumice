# XCU 2.3.1, 2.6.3: input is read line by line, so an alias defined inside a command substitution applies to its next line.
x=$(alias false=:
false)
echo "$?"
