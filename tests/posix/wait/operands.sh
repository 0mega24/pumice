# wait: no operand waits for all and gives 0; operands give the status of the last one, and a
# finished job gives its status again.
sh -c 'exit 3' & a=$!
sh -c 'exit 4' & b=$!
wait; echo "all $?"
wait $a $b; echo "a b $?"
wait $b $a; echo "b a $?"
wait $b; echo "again $?"
wait -- $a; echo "dashes $?"
