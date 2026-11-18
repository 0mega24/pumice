# XCU 2.7: a here-document is the input; an empty one is empty input.
cat <<EOF
hi
there
EOF
cat <<EOF
EOF
