# XCU 2.6.2: ${x:-w} uses w when x is unset.
unset x
echo ${x:-w}
echo ${x-w}
