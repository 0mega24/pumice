# XCU 2.7: a number before the operator picks the descriptor.
echo a 1>f; cat f
echo a >&2 2>f; cat f
{ echo e >&2; } 2>f; cat f
cat 0<f 2>/dev/null; echo x 3>g; cat g
