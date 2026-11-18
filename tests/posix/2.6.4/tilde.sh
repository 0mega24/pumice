# XCU 2.6.4: the text is expanded as in double quotes, so ~ before a name is the bitwise NOT.
root=5
echo $((~root)) $((~ root))
