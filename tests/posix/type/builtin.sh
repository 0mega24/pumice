# XCU type: shows how each name is read: keyword, special built-in, built-in, function, program.
mkdir bin
printf '#!/bin/sh\n' >bin/tool
chmod +x bin/tool
old=$PATH
PATH=bin
f() { :; }
type if cd . f tool nonexistent
a=$?
type
b=$?
type -x
c=$?
type nonexistent 2>/dev/null
d=$?
type cd nonexistent
e=$?
PATH=$old
echo $a $b $c $d $e
