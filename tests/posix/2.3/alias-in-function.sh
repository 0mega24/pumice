# 0026: a function body keeps the words as they were parsed.
f() { alias g='echo hi'; g; }
f 2>/dev/null
echo $?
g
