# XCU 2.6.6: bracket expressions and !.
mkdir d
: >d/a; : >d/b; : >d/c
echo d/[ab]
echo d/[!a]
echo d/[a-b]*
