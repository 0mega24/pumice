# trap: with no operand, trap writes each trap as a command that sets it again, EXIT first.
trap "echo it's" INT
trap '' TERM
trap 'echo bye' EXIT
trap
