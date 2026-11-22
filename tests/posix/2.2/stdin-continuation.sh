# XCU 2.2.1: a backslash-newline in a script read from standard input is removed.
sh=$(readlink /proc/$$/exe)
printf 'echo 123\\\n456\n' | "$sh"
printf 'echo a \\\n\\\nb\n' | "$sh"
printf 'ec\\\nho c\n' | "$sh"
printf 'for i in 1 2\\\n3; do echo $i; done\n' | "$sh"
printf 'echo x |\\\ncat\n' | "$sh"
printf 'case a \\\ni\\\nn a) echo y;; e\\\nsac\n' | "$sh"
printf 'f=foo\necho $\\\n{\\\nf\\\n}\n' | "$sh"
