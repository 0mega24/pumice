# kill: errors give 2, a signal that fails gives 1.
kill; echo "none $?"
kill -s; echo "no arg $?"
kill -s FOO $$; echo "bad name $?"
kill -FOO $$; echo "bad option $?"
kill -l FOO; echo "list word $?"
kill -l 999; echo "list number $?"
kill -l 0; echo "list zero $?"
kill -x $$; echo "letter $?"
kill -65 $$; echo "too big $?"
kill -l 129; kill -l 192; kill -l 193; echo "list high $?"
kill -l 65; echo "list 65 $?"
kill -l 64; kill -l 128; echo "list 128 $?"
kill abc; echo "word $?"
kill -9; echo "no pid $?"
true & p=$!
wait
kill $p; echo "gone $?"
