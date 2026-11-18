# XCU 2.6.3: exit in a substitution leaves only the substitution.
x=$(echo a; exit 4; echo b)
echo "$x $?"
echo $(exit 5) $?
