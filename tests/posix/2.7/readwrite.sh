# XCU 2.7.7: <> opens for reading and writing.
echo abc >f
cat 0<>f
echo XY 3<>f >&3
cat f
