# XCU 2.7.6: n>&- and n<&- close a descriptor; closing a closed one is no error.
echo a 5>&-
echo b 5<&-
cat <&- 2>/dev/null
echo after
