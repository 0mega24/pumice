cat >lib.sh <<'EOF'
## b: second one
## a: first one
not a doc line
## bad name: skipped
f() { :; }
EOF
. ./lib.sh
doc
doc a
doc nope
echo s$?
