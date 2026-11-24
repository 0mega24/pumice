# Not in bash, which fills the memory: too many words, or a nesting that is too deep, is an error.
p() { printf '<%s>' "$@"; echo; }
(p {1..1000000000}; echo not here) 2>/dev/null || echo too many
(p {1..999}{1..999}{1..999}; echo not here) 2>/dev/null || echo too many
(n=$(printf '%200s' '' | sed 's/ /{a,/g'); m=$(printf '%200s' '' | tr ' ' '}'); eval "p $n$m"; echo not here) 2>/dev/null || echo too deep
set -- {1..20000}; echo $#
