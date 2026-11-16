# XCU 2.10: here-document in command substitution.
echo "$(cat <<EOF
hi
EOF
)"
