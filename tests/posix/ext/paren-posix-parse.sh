# In posix mode the parser reads `((` as two subshells: a here-document body after the `))` line is
# a body, the nesting has a limit, and the text is not run again. The output is that of dash.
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
s=$(printf '%400s' '' | tr ' ' '('); e=$(printf '%400s' '' | tr ' ' ')')
(eval "${s}echo not$e") 2>err; echo $?; grep -c 'nesting too deep' err
