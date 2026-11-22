# XCU 2.6.2: "$@" in the word of ${v-word} and ${v+word} keeps one field for each parameter.
b() { printf '[%s]' "$@"; echo; }
set a 'b  b' cc
unset foo
b ${foo:-"$@"}
b ${1+"$@"}
set '' '' ''
b ${1+"$@"}
set ' ' ' '
b ${foo-"$@"}
x=${1+"$@"}; b "$x"
