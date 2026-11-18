# XCU 2.7: a command with only a redirection creates the file.
>f; cat f; echo x
echo a >f; >f; cat f
echo a >f; <f; echo b
