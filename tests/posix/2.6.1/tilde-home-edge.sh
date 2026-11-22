# XCU 2.6.1: the result of a tilde expansion is quoted, so an empty HOME gives one empty field; a
# trailing slash of HOME is not doubled by the slash of the word.
HOME=
set -- ~; echo $#
HOME=/foo/bar/
echo ~ ~/~
HOME=/
echo ~ ~/foo
HOME=//
echo ~ ~/foo
