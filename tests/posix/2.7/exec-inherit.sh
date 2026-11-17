# XCU 2.14 exec: a descriptor opened by exec is inherited by commands.
exec 3>f
sh -c "echo a >&3"
cat f
