# XCU 2.9.1: a function is found before a regular utility.
echo() { printf 'fn\n'; }
echo a
