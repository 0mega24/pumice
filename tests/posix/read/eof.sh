# XCU read: end of input before a newline sets the variables and gives status 1.
PATH=/nonexistent
{ read a b; echo "s=$? <$a><$b>"; } <<'X'
no newline
X
printf 'short' | { read a b; echo "s=$? <$a><$b>"; }
printf '' | { read a; echo "s=$? <$a>"; }
printf '\n' | { read a; echo "s=$? <$a>"; }
printf 'a b\\' | { read a b; echo "s=$? <$a><$b>"; }
printf 'a b\\' | { read -r a b; echo "s=$? <$a><$b>"; }
