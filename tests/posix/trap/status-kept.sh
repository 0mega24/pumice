# trap: $? in the action is the status before it, and the action does not change $?.
trap 'echo "in $?"; false' USR1
false
kill -s USR1 $$
echo "after $?"
