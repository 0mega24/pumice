# XCU read: with -d the line ends at the first byte of the delimiter.
{
read -d : a b
read -d x c d
} <<\END
A B:C D ExF
END
echo "[$a] [$b] [$c] [$d]"
echo v | { read - x 2>/dev/null || echo failed; }
