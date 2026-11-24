echo 'echo "$# $*"; shift; v=$1' >lib
set -- a b
source ./lib x y z; echo "$v $*"
. ./lib; echo "$v $*"
source ./nosuch; echo $?
source; echo $?
f() { . ./lib 1 2; echo "$*"; }
f p q
