# XCU read: the default IFS splits at white space and the last variable gets the rest.
PATH=/nonexistent
read a b c <<X
  one   two  three   four  
X
echo "<$a><$b><$c>"
read a b <<X
only
X
echo "<$a><$b>"
read a <<X
  lead and trail  
X
echo "<$a>"
unset IFS
read a b <<X
x   y z
X
echo "<$a><$b>"
