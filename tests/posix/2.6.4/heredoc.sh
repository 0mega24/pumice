# XCU 2.6.4: arithmetic in a here-document.
n=6
cat <<END
$((n * 7)) $((n << 1))
END
