# XCU 2.4: a quoted reserved word is not reserved.
f() { echo called; }
'if' 2>/dev/null
echo $?
