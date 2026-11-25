# A function's `local` hides a read-only local of its caller; a read-only global stays refused.
f() { local -r x=1; g; echo "f $x"; }
g() { local x=2; echo "g $x"; }
f
readonly y=1; h() { local y; }; h 2>/dev/null || echo refused
