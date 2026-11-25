# In the default mode `==` is `=` in `test` and `[` (0035). The output is that of bash.
test a == a; echo $?
test a == b; echo $?
[ a == a ]; echo $?
[ a == b ]; echo $?
[ a != b ]; echo $?
[ ! a == b ]; echo $?
[ \( a == a \) ]; echo $?
[ a == a -a b == b ]; echo $?
[ a == a -a a == b ]; echo $?
[ a == b -o x == x ]; echo $?
[ -n a -a a == a ]; echo $?
[ = == = ]; echo $?
