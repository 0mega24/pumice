# XCU 2.2: a dollar-single-quotes word ends at an escaped NUL.
printf '[%s]' $'a\0b'
