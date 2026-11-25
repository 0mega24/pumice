# `type -a` (bash): each definition, in the order alias, keyword, function, built-in, then every PATH
# folder that has the program. A name with a slash is a path: it is not searched in PATH.
mkdir a b
printf '#!/bin/sh\n' >a/tool
cp a/tool b/tool
chmod +x a/tool b/tool
sed=$(command -v sed)
PATH=$PWD/a:$PWD/b
alias al='echo hi'
cd() { :; }
t() { type -a "$@" 2>&1 | "$sed" "s|$PWD|.|g"; }
t al cd if tool nosuch
t ./a/tool "$PWD/b/tool"
(set -o posix; type -a tool; echo $?)
