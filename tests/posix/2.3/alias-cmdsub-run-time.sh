# XCU 2.3.1: a command substitution is read when it runs, so it gets the aliases of that time.
alias e=:
f() { alias e=echo; echo "$(e ok)"; }
f
alias echo=')'
g() { printf '%s\n' "$(echo x)"; }
unalias echo
g
