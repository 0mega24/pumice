# XCU 2.6.2: the word of ${v-w} is split unless it is quoted.
unset x
set -- ${x-a b}
echo $#
set -- "${x-a b}"
echo $#
set -- ${x-"a b"}
echo $#
set -- ${x:-}
echo $#
