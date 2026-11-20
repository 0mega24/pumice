# XCU 2.9.3.1: an asynchronous list that is not one simple command runs all of it in the child.
true && sh -c 'echo second' &
wait $!
echo "and $?"
! sh -c 'exit 3' &
wait $!
echo "negated $?"
sh -c 'echo piped' | cat &
wait $!
echo "pipeline $?"
