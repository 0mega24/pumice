# kill: errors give 2, a signal that fails gives 1.
kill; echo "none $?"
kill -s; echo "no arg $?"
kill -s FOO $$; echo "bad name $?"
kill -FOO $$; echo "bad option $?"
kill -l FOO; echo "list word $?"
kill -l 999; echo "list number $?"
kill -l 0; echo "list zero $?"
kill -x $$; echo "letter $?"
kill abc; echo "word $?"
kill -9; echo "no pid $?"
true & p=$!
wait
kill $p; echo "gone $?"
