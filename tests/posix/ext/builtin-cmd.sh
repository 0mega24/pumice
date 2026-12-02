# `builtin NAME ARGS` runs the built-in NAME, never a function of that name (bash).
echo() { printf 'function\n'; }
echo hi
builtin echo hi
builtin echo -n a b; printf '\n'
builtin printf '%s\n' 'x y'
builtin nosuch 2>/dev/null; printf '%s\n' $?
builtin 2>/dev/null; printf '%s\n' $?
cd() { printf 'fn cd\n'; }
builtin cd / && pwd
