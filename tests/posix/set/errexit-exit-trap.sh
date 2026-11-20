# set -e leaves through the EXIT trap, with the status of the failed command.
set -e
trap 'echo "trap $?"' EXIT
echo a
(exit 4)
echo not-reached
