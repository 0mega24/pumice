# The unmodified file loads with no output and status 0.
. "${0%/*}/../fixtures/setup"
. "${0%/*}/../fixtures/bash-completion-env"
. "$PUMICE_BASH_COMPLETION/bash_completion" >out 2>&1
echo $?
cat out
