# XCU 2.7: a write to a closed descriptor fails and the descriptor is back after.
echo a >&-; echo after
cat <&- 2>/dev/null; echo x
