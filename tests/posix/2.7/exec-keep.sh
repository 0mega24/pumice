# XCU 2.14 exec: redirections of exec without a command stay open.
exec 3>f
echo a >&3
echo b >&3
cat f
