# XCU read: a non-white-space IFS character ends a field, empty fields stay.
PATH=/nonexistent
IFS=: read a b c <<X
a:b:c:d
X
echo "<$a><$b><$c>"
IFS=: read a b c <<X
a::c
X
echo "<$a><$b><$c>"
IFS=: read a b <<X
:x
X
echo "<$a><$b>"
IFS=: read a b <<X
a:b:
X
echo "<$a><$b>"
IFS=: read a b <<X
a:b::
X
echo "<$a><$b>"
IFS=: read a <<X
a:b:c:
X
echo "<$a>"
