# XCU 2.6.4: the side that is not taken is not evaluated.
echo $((0 && 1 / 0)) $((1 || 1 / 0)) $((1 ? 2 : 1 / 0))
echo $((0 && (x = 5))) ${x-unset}
