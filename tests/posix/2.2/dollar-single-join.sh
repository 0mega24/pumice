# XCU 2.2: a dollar-single-quotes word is one field with its escapes decoded.
printf '[%s]' $'a\tb  c\x41\101' $'' x$'\n'y
