# XCU 2.6.2: the word of ${v?w} is expanded and written.
unset x
y=custom
echo ${x:?$y text}
echo not reached
