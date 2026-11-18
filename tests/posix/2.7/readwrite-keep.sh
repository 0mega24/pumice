# XCU 2.7: <> keeps the content, writes from the start and creates.
echo abc >f; cat 0<>f
echo abc >f; { echo X >&3; } 3<>f; cat f
echo a 3<>new; cat new
