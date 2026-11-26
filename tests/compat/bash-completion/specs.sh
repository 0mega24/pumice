# The file sets as many specs as in bash.
. "${0%/*}/../fixtures/setup"
. "${0%/*}/../fixtures/bash-completion"
complete -p | wc -l
