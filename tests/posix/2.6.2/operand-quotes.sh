# XCU 2.6.2: a tilde-prefix in the word of ${v-word} is expanded outside double quotes only; the
# text that ${v=word} assigns is split as an expansion; a backslash escapes the quote of a pattern.
b() { printf '[%s]' "$@"; echo; }
HOME=/home a=a
b ${a+~} "${a+~}"
b ${x-~} "${x-~}"
b ${y=\ a\ b} "${z=~}"
b "$y" "$z"
p="*''ok"
b ${p#'*'\'\'} "${p#'*'\'\'}"
b "${u-\'x}"
s=' '
b $s${u-a''}
x=x
b $x$s$s${u-''}
