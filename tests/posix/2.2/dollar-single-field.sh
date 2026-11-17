# XCU 2.2.4: a dollar-single-quotes word is one field; an empty one is an empty field.
printf '[%s]' $'a  b' $'' x$'c d'y
echo
