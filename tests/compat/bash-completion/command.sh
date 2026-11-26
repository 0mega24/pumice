# A wrapped command whose spec is `complete -C`: bash-completion runs the completer in a pipeline to
# `mapfile`, with `lastpipe` on and job control off, and puts the options back.
. "${0%/*}/../fixtures/setup"
. "${0%/*}/../fixtures/bash-completion"
completer() { printf '%s\n' "alpha-$2" "beta-$2" "after-$3"; }
complete -C completer wrapped
words sudo wrapped x ''
words sudo wrapped sub y
shopt -p lastpipe
shopt -po monitor noglob
# For a normal user `chown` offers no other user. `help` gives the options of `kill` and `pwd`.
words chown roo
words kill -S
words kill -s
words pwd -
