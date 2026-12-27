# `(I)pattern` and `(Ie)text` in a subscript give the place of the last item that matches, 0 for none (zsh).
a=(one two three two 't*')
print -r -- ${a[(I)two]} ${a[(I)one]} ${a[(I)nope]} ${a[(I)t*]} ${a[(Ie)t*]} ${a[(Ie)one*]} "${a[(I)two]:-x}"
n=two; print -r -- "${a[(I)$n]}"
if (( ! ${a[(I)nope]} )); then print none; fi
typeset -a e; print -r -- ${e[(I)x]}
