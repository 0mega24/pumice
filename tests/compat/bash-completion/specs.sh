# The file sets as many specs as in bash. The host adds one for each script of its /etc/init.d, so
# those stay out.
. "${0%/*}/../fixtures/setup"
. "${0%/*}/../fixtures/bash-completion"
complete -p | grep -vc '_comp_complete_service /'
