cat >lib.sh <<'EOF'
cat <<'EOT' >/dev/null
## h: in a here-document
EOT
echo '
## s: in a string
' >/dev/null
## real: a comment
echo hi ## tail: after a command
EOF
. ./lib.sh
doc
