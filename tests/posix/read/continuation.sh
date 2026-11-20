# XCU read: backslash-newline joins lines without -r, and stays with -r.
PATH=/nonexistent
read a b <<'X'
one\
two three
X
echo "<$a><$b>"
read -r a b <<'X'
one\
two three
X
echo "<$a><$b>"
