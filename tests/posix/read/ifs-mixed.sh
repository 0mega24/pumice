# XCU read: white space around a non-white-space IFS character is one separator.
PATH=/nonexistent
IFS=': ' read a b c <<X
 a : b :  c d 
X
echo "<$a><$b><$c>"
IFS=': ' read a b c <<X
a :: b
X
echo "<$a><$b><$c>"
IFS=': ' read a b c <<X
 a : b :  
X
echo "<$a><$b><$c>"
