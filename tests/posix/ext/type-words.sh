# `type -t`, `-p` and `-P` (bash), also with `-a`.
mkdir a b c
printf '#!/bin/sh\n' >a/tool
cp a/tool b/tool
cp a/tool b/cd
chmod +x a/tool b/tool b/cd
sed=$(command -v sed)
cp=$(command -v cp)
PATH=$PWD/a:$PWD/b
shopt -s expand_aliases 2>/dev/null
alias al='echo hi'
fn() { :; }
t() { out=$(type "$@" 2>&1); r=$?; echo "$* = $r"; [ -z "$out" ] || echo "$out" | "$sed" "s|$PWD|.|g"; }
for n in al fn cd : if tool nosuch ./a/tool /; do t -t $n; t -p $n; t -P $n; done
t -t tool nosuch fn
t -p tool nosuch fn
t -P tool nosuch fn
t -t
for o in -at -ap -aP; do t $o cd tool; done
tool() { :; }
for o in -t -p -P -at -ap -aP -tp -pt -tP -Pt -pP; do t $o tool; done
t -t -- tool
# `-p` gives the path that the shell remembers, as `type` does.
unset -f tool
PATH=$PWD/c:$PWD/b
tool
"$cp" b/tool c/tool
for o in -t -p -ap; do t $o tool; done
# `-P` gives the path that the shell remembers, also when the file is gone; with `-a` it comes
# before the ones of `PATH`.
unset -f tool; PATH=$PWD/c:$PWD/b
tool
"$cp" b/tool c/tool
t -P tool
t -aP tool
"${cp%cp}rm" b/tool
t -P tool
hash -r
t -P tool
hash -p /bin/sh tool alone
for n in tool alone; do t -P $n; done
t -p alone
hash -p /bin/sh fn; t -P fn
hash -p /nonexistent/x cd; t -P cd
# `-P` keeps a remembered path with no file, also for a name that `PATH` does not have.
hash -p /nonexistent/x alone; t -P alone; t -P alone; t -Pt alone
