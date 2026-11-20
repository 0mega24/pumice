# trap: return in an action that runs in a function ends the function.
trap 'return 3' USR1
f() { kill -s USR1 $$; echo not reached; }
f
echo "f gave $?"
