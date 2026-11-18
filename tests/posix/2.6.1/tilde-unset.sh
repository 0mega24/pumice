# XCU 2.6.1: with HOME unset the word stays.
unset HOME
echo ~ ~/x
x=~; echo "$x"
