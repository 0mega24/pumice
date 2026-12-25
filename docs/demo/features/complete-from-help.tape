# Records docs/demo/features/complete-from-help.gif: complete --from-help: a completion spec made from the --help text of a program.
# Run from the repo root: make demos TAPES=docs/demo/features/complete-from-help.tape

Output docs/demo/features/complete-from-help.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' "PS1='%B%F{12}%c %F{15}\$%f%b '" > .pshrc` Enter
Type `mkdir -p bin && printf '%s\n' '#!/bin/sh' 'cat <<EOF' 'usage: backup [options] DIR' '  -n, --dry-run     show what would be copied' '  -q, --quiet       print nothing' '      --exclude PAT skip files that match PAT' 'EOF' > bin/backup && chmod +x bin/backup` Enter
Type `export PATH="$PWD/bin:$PATH"` Enter
Type `psh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type "complete --from-help backup" Enter Sleep 1500ms
Type "backup --" Sleep 400ms Tab Sleep 2500ms Ctrl+C Sleep 300ms Ctrl+U Sleep 300ms Ctrl+U Sleep 500ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
