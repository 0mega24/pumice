# XCU 2.9.1.1: a function is found before PATH.
cat() { echo fn; }
cat
unset -f cat
echo a | cat
