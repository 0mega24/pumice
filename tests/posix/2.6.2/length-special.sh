# XCU 2.6.2: ${#v} counts bytes; unset gives 0; $@ and $* count the joined text.
unset x
echo ${#x} ${#}
set -- aa b
echo ${#1} ${#@} ${#*} ${#}
y=
echo ${#y}
