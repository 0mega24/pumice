# XCU 2.7.4: here-document expands parameters.
x=1
cat <<EOF
v=$x
EOF
