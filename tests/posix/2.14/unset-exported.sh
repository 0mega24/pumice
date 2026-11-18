# XCU 2.14: unset removes the variable from the environment of children.
export x=1
unset x
sh -c 'echo "[${x-gone}]"'
