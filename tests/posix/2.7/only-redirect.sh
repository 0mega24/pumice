# XCU 2.7: a command with only redirections still performs them.
echo old >f
>f
cat f
>g
cat g
echo done
