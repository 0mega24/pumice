# XCU 2.7.4: a quoted delimiter stops expansion.
x=1
cat <<'EOF'
v=$x
EOF
