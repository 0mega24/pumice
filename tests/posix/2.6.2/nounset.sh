# XCU 2.6.2: with set -u an unset parameter is an error, except $@ and $*.
set -u
unset x
echo ${x-d} ${x:-d} "[${x+a}]" ${x:=e}
set --
echo "$@" $* ${#@} ${#*} ${#-}
(echo $gone) 2>/dev/null
echo $?
(echo ${#nope}) 2>/dev/null
echo $?
(echo ${nope#a}) 2>/dev/null
echo $?
(echo $1) 2>/dev/null
echo $?
