# XCU 2.13: brackets and tildes without a pattern are literal.
printf '%s' [ a ]
printf '%s' a]b[
printf '%s' a\~ \~
