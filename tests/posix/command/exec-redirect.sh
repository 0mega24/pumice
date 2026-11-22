# XCU 2.14 command: the redirections of `command exec` stay in the shell.
command exec 3<<\END
here
END
cat <&3
command exec 4</nonexistent-psh-file 2>/dev/null
echo alive
