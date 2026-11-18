# XCU 2.7: a redirection on a group is undone after it.
{ echo a; echo b; } >f; echo c; cat f
echo a >f; { cat; } <f; echo b
