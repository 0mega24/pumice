# In posix mode the parser reads `((` as two subshells: a here-document body after the `))` line is
# a body, and the text is not run again, also in `$(( ))`, a here-document and `PS4`. The output is
# that of dash.
(set -o posix) 2>&- && set -o posix
((cat <<E))
after
E
((cat <<E
inside
E
))
echo piped | ((cat))
(eval '((echo e))'); echo `((echo bq))`; echo $( ((echo cs)) ); f() ((echo fn)); f
echo $(($( ((echo 3)) ) + 1))
cat <<X
$(($( ((echo 4)) )))
X
PS4='$( ((echo t)) )'; (set -x; :) 2>&1 | grep -c '^t'
