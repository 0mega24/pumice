# XCU 2.7: a built-in gets its redirections and then loses them.
: >f; echo a; cat f
echo a >f; : <f; echo ok
