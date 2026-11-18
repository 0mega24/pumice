# XCU 2.14: readonly -p lists the read-only names.
readonly r=2 q
readonly -p | grep -E '^readonly (r|q)([=]|$)'
