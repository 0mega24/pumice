# XCU 2.6.2: the word expands only when it is used, and can hold expansions.
y=world
z=ab.c
echo ${x-hello $y} "${x-"$y"}" ${x:-${z%.c}}
x=set
echo ${x-${undefined?not used}}
