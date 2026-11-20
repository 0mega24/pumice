# trap: "-" resets a condition; a first operand that is a condition resets all operands.
trap 'echo a' INT TERM USR1
trap - INT
trap
echo --
trap 15 USR1
trap
