# XCU printf: \0 in the format gives a NUL byte.
printf '\0a\n' | od -An -c
