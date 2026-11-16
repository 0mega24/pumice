# XCU 2.6.3: $(..) gives the output without trailing newlines.
x=$(printf 'a\n\n')
echo "[$x]"
