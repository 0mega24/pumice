# Records docs/demo/features/history-search.gif: history: Up with typed text visits only matching lines, Ctrl-R searches.
# Run from the repo root: make demos TAPES=docs/demo/features/history-search.tape

Output docs/demo/features/history-search.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' "PS1='%B%F{12}%c %F{15}\$%f%b '" > .pshrc` Enter
Type `printf '%s\n' 'echo first' 'ls -la /etc' 'echo second' 'date +%Y' 'echo third' > .bash_history && psh -c 'history import bash' >/dev/null` Enter
Type `psh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type "echo" Sleep 500ms Up Sleep 900ms Up Sleep 900ms Up Sleep 1200ms Ctrl+U Sleep 500ms
Ctrl+R Sleep 600ms Type "date" Sleep 1500ms Enter Sleep 1500ms
Ctrl+C Sleep 300ms
Type "fc -l -3" Sleep 300ms Enter Sleep 2000ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
