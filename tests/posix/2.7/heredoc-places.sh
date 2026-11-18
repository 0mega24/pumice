# XCU 2.7: a here-document on a subshell, in a pipeline and two on one line.
(cat) <<EOF
b
EOF
cat <<EOF | tr a b
aaa
EOF
cat <<A; cat <<B
a
A
b
B
