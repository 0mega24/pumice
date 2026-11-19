# XCU 2.6.6: a leading period in the pattern matches dot entries; [.] and ? do not.
mkdir d
: >d/.a; : >d/b
echo d/.*
echo d/"."*
echo d/[!.]*
echo d/[.]*
echo d/?a
