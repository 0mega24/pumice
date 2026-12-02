# `${+name}` is 1 when the parameter or the element is set, else 0 (zsh).
unset nope
x=1 e= a=(p q) ; typeset -A m=([k]=v)
print -r -- ${+x} ${+e} ${+nope} ${+a} ${+a[1]} ${+a[5]} ${+m} ${+m[k]} ${+m[z]} "${+x}" ${+PATH}
f() { print -r -- ${+funcs}; }
f
