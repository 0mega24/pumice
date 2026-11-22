# XCU 2.9.1.1: an operand of export or readonly that looks like an assignment is expanded as an
# assignment, with no field splitting or pathname expansion.
>tmpfile
a='1  *  2'
export A=$a
echo "$A"
readonly B=$a
echo "$B"
HOME=/h
export C=~:~
echo "$C"
command export D=$a
echo "$D"
