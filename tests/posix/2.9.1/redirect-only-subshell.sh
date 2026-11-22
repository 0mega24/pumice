# XCU 2.9.1.4: with no command name the redirections are performed in a subshell, so a ${x=word} in a target does not assign in the shell.
unset x y
< ${x=no/such/file}
echo "[${x-unset}]"
y=1 > ${x=out}
echo "[${x-unset}] [$y]"
