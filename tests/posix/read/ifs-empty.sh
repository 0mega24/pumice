# XCU read: an empty IFS does no splitting and strips nothing.
PATH=/nonexistent
IFS= read a b <<X
  a b  
X
echo "<$a><$b>"
