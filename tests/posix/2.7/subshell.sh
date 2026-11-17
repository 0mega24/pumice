# XCU 2.7: a redirection on a subshell.
(echo a; echo b) >f
echo c
cat f
