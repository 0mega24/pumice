# XCU command -p: the search uses a default PATH, not PATH.
mkdir bin
printf '#!/bin/sh\necho mine\n' >bin/true2
chmod +x bin/true2
old=$PATH
PATH=bin
command -p -v true2
a=$?
command -p cd .
b=$?
command -pv cd
command -p -V cd
command -v true2
c=$?
PATH=$old
echo $a $b $c
