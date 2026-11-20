# XCU command -v and -V: the name, or how the name is read; 127 when it is not found.
mkdir bin
printf '#!/bin/sh\n' >bin/tool
chmod +x bin/tool
old=$PATH
PATH=bin
f() { :; }
for n in if cd . f tool nonexistent; do
    command -v $n
    a=$?
    command -V $n
    b=$?
    PATH=$old
    echo "v=$a V=$b"
    PATH=bin
done
command -v
a=$?
command -V
b=$?
command -v tool cd
command -vV tool
command -Vv tool
command -v -- cd
command -v ./bin/tool nonexistent/tool
c=$?
PATH=$old
echo $a $b $c
