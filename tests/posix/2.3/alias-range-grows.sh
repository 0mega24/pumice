# XCU 2.3.1: the range of an alias grows when an alias in its value is replaced by a longer text.
alias aaa='bbb aaa' bbb='echo '
: ; aaa
