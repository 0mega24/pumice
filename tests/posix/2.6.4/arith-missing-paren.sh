# XCU 2.6.3: a $(( that is not closed by )) before the end of the script is a syntax error, even where a command substitution would parse.
echo before
echo $((cat <<EOF
+(
EOF
))
