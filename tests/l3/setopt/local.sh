# `localoptions` and `localtraps` put the options and the traps of a function back at its end (zsh).
show() { [[ -o $1 ]] && print on || print off; }
f() { setopt nullglob; setopt localoptions noglob; show noglob; }
f; show noglob; show nullglob
g() { setopt noglob; }
g; show noglob; unsetopt noglob
trap 'print outer' USR1
h() { setopt localtraps; trap 'print inner' USR1; trap 'print two' USR2; kill -USR1 $$; trap - USR1; }
h; kill -USR1 $$
i() { setopt localoptions localtraps; unsetopt localoptions; setopt nullglob; }
i; show nullglob
