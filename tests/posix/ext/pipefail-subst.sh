# pipefail reaches the status of a command substitution, and a subshell.
set -o pipefail
x=$(false | env printf 1); echo $?
(false | env printf 1 >/dev/null); echo $?
x=$(true | env printf 1); echo $?
