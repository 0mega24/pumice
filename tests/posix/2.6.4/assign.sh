# XCU 2.6.4: assignment operators, right to left.
x=5
echo $((x += 3)) $((x -= 1)) $((x *= 2)) $((x /= 7)) $((x %= 3))
echo $((x <<= 4)) $((x >>= 2)) $((x &= 6)) $((x ^= 1)) $((x |= 8)) $x
echo $((a = b = 4)) $a $b
echo $((1 ? 2 : 3)) $((0 ? 2 : 0 ? 3 : 4))
