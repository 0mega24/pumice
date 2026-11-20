# XCU 2.9.3.1: $! is the process of a background simple command, with no second process.
sh -c 'echo $$ >pid' &
wait $!
read pid <pid
[ "$pid" = "$!" ] && echo same || echo "differ"
