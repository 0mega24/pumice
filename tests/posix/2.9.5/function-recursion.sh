# XCU 2.9.5: a function calls itself.
count() { if [ "$1" -gt 0 ]; then echo $1; count $(($1 - 1)); fi; }
count 3
