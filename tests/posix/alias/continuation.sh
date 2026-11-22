# XCU 2.2.1, 2.3.1: a backslash-newline between the words of an alias value, and between the words that the next alias checks, is removed.
alias echo='\
echo\
 ' foo='\
bar\
' bar=X
echo           \
foo
