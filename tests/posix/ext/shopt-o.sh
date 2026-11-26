# `shopt -o` (bash): the options of `set -o`.
shopt -o errexit noglob; echo $?
set -f
shopt -po errexit noglob; echo $?
shopt -qo noglob; echo $?
shopt -qo noglob errexit; echo $?
shopt -so errexit; echo $?; shopt -po errexit
shopt -uo errexit noglob; echo $?; shopt -po errexit noglob
shopt -so pipefail; false | true; echo $?
shopt -o bogus noglob; echo $?
# bash gives status 0 here, psh 1 (crates/psh/tests/exec.rs).
shopt -so bogus
shopt -suo noglob; echo $?
shopt -o lastpipe; echo $?
# Only the names that both shells have.
o() { grep -E '(^| )(errexit|monitor|noglob|nounset|pipefail|posix)( |	|$)' | LC_ALL=C sort; }
set -u
shopt -o | o
shopt -po | o
shopt -so | o
shopt -uo | o
shopt -pso | o
# `-o monitor` turns job control on and off, so it decides what `lastpipe` does.
r=$(shopt -po monitor); echo "$r $?"
shopt -s lastpipe
shopt -so monitor; x=old; echo m | read x; echo "$x"
$r; echo m | read x; echo "$x"
