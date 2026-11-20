# -o pipefail: the status of a pipeline is that of the last command that failed.
false | true; echo "$?"
set -o pipefail
false | true; echo "$?"
true | false | true; echo "$?"
(exit 3) | (exit 4) | true; echo "$?"
true | true; echo "$?"
! false | true; echo "$?"
set +o pipefail
false | true; echo "$?"
(set -e -o pipefail; false | true; echo not-reached); echo "status $?"
(set -e; false | true; echo with-e-only)
set -o pipefail
echo "[$-]"
