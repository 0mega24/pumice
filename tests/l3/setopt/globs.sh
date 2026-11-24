touch .h A
setopt nullglob
echo zz*
unsetopt nullglob
setopt globdots
echo * | tr ' ' '\n' | sort | tr '\n' ' '; echo
unsetopt globdots
setopt nocaseglob
echo a*
