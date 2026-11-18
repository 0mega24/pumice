# XCU 2.7: a redirection on a subshell stays in the subshell.
(echo a; echo b) >f; cat f
(echo a) >f; echo b; cat f
(cat) <f 2>/dev/null; echo x
