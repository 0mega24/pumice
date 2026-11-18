# XCU 2.7: a backslash in an unquoted body escapes dollar, backquote and backslash.
cat <<EOF
\$x \`y\` \\ \n
EOF
cat <<'EOF'
a $x `y` \n
EOF
