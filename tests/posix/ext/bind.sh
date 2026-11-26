# `bind -v` and `bind -V` list the readline variables that bash-completion reads, with the values of
# psh; the other forms are errors. bash lists all of its variables.
bind -v; echo $?
bind -V; echo $?
for form in -x -p -q '"\C-x": foo' -vx; do bind "$form"; echo $?; done
bind; echo $?
bind -v -x; echo $?
