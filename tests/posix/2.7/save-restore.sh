# XCU 2.7: a redirection on a special built-in is undone after it.
: >f
echo visible
: 7>g
echo a 2>/dev/null >&7
echo after
