# XCU 2.7.4: a here-document expands command substitutions and quotes stay literal.
x=v
cat <<EOF
$(echo sub) `echo back` ${x} "q" 's' \$x \\ $(echo "a  b")
EOF
cat <<'EOF'
$(echo no) `no`
EOF
