# XCU read: reads one byte at a time, so the bytes after the line stay for the next command.
cat >file <<'X'
first line
second line
third line
X
{ read a; cat; } <file
echo "a=$a"
{ read a; read b; cat; } <file
echo "a=$a b=$b"
