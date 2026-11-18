# XCU 2.14: export -p lists exported names, with the value when one is set.
x='a b'; export x z
export -p | grep -E '^export (x|z)([=]|$)'
