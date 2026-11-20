# XCU read: without -r a backslash quotes the next byte; with -r it is data.
PATH=/nonexistent
read a b <<'X'
x\ y z
X
echo "<$a><$b>"
read a <<'X'
p\\q
X
echo "<$a>"
read -r a <<'X'
p\\q
X
echo "<$a>"
IFS=: read a b <<'X'
x\:y:z
X
echo "<$a><$b>"
read a b <<'X'
\q r
X
echo "<$a><$b>"
