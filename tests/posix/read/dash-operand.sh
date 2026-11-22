# XCU read: a lone "-" is an operand, so it is a bad variable name.
echo v | { read - x 2>/dev/null || echo failed; }
