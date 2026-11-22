# wait: a process that is not a background process of the shell gives 127.
wait 99999; echo "unknown $?"
wait 0; echo "zero $?"
true & p=$!
wait $p 99999; echo "last unknown $?"
true & q=$!
wait 99999 $q; echo "last known $?"
( wait $p; echo "subshell $?" )
