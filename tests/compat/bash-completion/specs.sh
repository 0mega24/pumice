# The file sets as many specs as in bash. The host adds some, so they stay out: one for each script of
# its /etc/init.d, and those of the files in its /etc/bash_completion.d.
. "${0%/*}/../fixtures/setup"
BASH_COMPLETION_COMPAT_DIR=$PUMICE_BASH_COMPLETION/bash_completion.d
. "${0%/*}/../fixtures/bash-completion"
complete -p | grep -vc '_comp_complete_service /'
