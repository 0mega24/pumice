# XCU 2.7.4: the shell expands the body once, before the command starts.
/bin/cat <<EOF
${z=set}
EOF
echo $z
cat <<EOF >$(echo f)
$(echo body)
EOF
cat f
