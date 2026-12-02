# `$!` is the last process substitution, and `wait` gives its status, running or ended.
: <(sleep 0.1; exit 7); wait $!; echo $?
: <(exit 3); sleep 0.1; : ; wait $!; echo $?
