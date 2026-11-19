# XCU 2.6.6: several components, and a literal one in the middle.
mkdir d d/x d/y
: >d/x/f; : >d/y/f; : >d/y/g
echo d/*/f
echo d/x/f*
echo d/*/*
echo ./d/*/f
echo d/*/z
