# XCU 2.6.6: a last component that has a pattern needs read permission of its folder only; a component without a pattern shall have search permission.
mkdir -p foo/d
touch foo/d/file
chmod a-x foo/d
echo foo/d*/f*e
echo foo/d*/file
chmod a+x foo/d
