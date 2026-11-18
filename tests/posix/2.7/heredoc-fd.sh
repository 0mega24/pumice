# XCU 2.7: a here-document can have another descriptor.
cat 3<<EOF <&3
x
EOF
