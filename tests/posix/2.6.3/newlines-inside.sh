# XCU 2.6.3: only the trailing newlines go; the ones inside stay.
x=$(printf 'a\n\nb\n\n\n')
echo "[$x]"
x=$(printf '\n\n')
echo "[$x]"
