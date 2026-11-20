# XCU hash: a name that is found gives 0; a name that is not found is reported with status 1.
mkdir bin
printf '#!/bin/sh\n' >bin/tool
chmod +x bin/tool
old=$PATH
PATH=bin
hash tool
a=$?
hash nonexistent
b=$?
hash tool nonexistent
c=$?
hash -r
d=$?
hash -r nonexistent
e=$?
hash -x
f=$?
hash cd
g=$?
PATH=$old
echo $a $b $c $d $e $f $g
