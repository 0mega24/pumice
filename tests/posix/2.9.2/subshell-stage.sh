# XCU 2.9.2: pipeline stages run in subshells (the effect on variables).
x=1
echo a | { x=2; cat >/dev/null; }
echo $x
