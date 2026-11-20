# XCU 2.9.1.4: a function comes before a regular built-in, and command skips the function.
true() { echo function; return 1; }
true
echo "status=$?"
command true
echo "command=$?"
