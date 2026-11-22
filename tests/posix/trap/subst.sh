# XCU trap: the traps are written also in a command substitution, and -p writes a named trap.
trap 'echo x' USR1
p=$(trap)
echo "[$p]"
trap -p USR1
trap -p INT
