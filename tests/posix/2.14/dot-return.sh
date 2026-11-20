# XCU 2.14 dot: return ends the file, also in a function, and the function goes on.
printf 'echo in\nreturn 3\necho no\n' >inc
. ./inc
echo "top=$?"
f() { . ./inc; echo "after=$?"; return 4; }
f
echo "f=$?"
