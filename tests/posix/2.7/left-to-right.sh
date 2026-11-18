# XCU 2.7: redirections run left to right.
{ echo e >&2; } 2>&1 >/dev/null | cat
{ echo e >&2; } >/dev/null 2>&1 | cat
