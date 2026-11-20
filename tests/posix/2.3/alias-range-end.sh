# XCU 2.3.1: the range of an alias ends where its value ends, so a later word of the same name is substituted.
alias aaa='bbb;' bbb=echo
: ; aaa aaa
echo $?
