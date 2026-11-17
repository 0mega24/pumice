# XCU 2.7: a redirection on a group applies to the whole group and is undone after it.
{ echo a; echo b; } >f
echo c
cat f
