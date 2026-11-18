# XCU 2.7: > truncates, >> appends and creates.
echo aaa >f; echo b >f; cat f
echo a >f; echo b >>f; cat f
rm f
echo a >>f; cat f
