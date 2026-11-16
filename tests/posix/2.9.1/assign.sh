# XCU 2.9.1: assignments before a command are in its environment only.
x=1 sh -c 'echo $x'
echo "[${x-unset}]"
