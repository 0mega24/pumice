# The history names of `setopt`: three are always on in psh, so they are listed and `unsetopt` of one is an error.
setopt | grep -c '^\(append\|incappend\|share\)history$'
unsetopt sharehistory 2>&1 | sed 's/^.*unsetopt/unsetopt/'
setopt nosharehistory 2>&1 | sed 's/^.*setopt/setopt/'
