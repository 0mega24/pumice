# XCU 2.6.5: an empty quote before or after an expansion is a field of its own when the expansion
# ends or starts with a separator.
b() { printf '[%s]' "$@"; echo; }
a= s=' ' c=' - '
b 1 ''$a'' ""$a""
b 2 ''$s'' ""$s""
b 3 ''$c'' ""$c""
b 4 $s'' ""$s
