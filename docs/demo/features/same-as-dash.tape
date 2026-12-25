# Records docs/demo/features/same-as-dash.gif: one POSIX script, the same output in dash and psh.
# Run from the repo root: make demos TAPES=docs/demo/features/same-as-dash.tape

Output docs/demo/features/same-as-dash.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' 'for f in /etc/hostname /etc/os-release; do' '  set -- $(wc -c < "$f")' '  printf "%-16s %6d bytes\n" "${f##*/}" "$1"' 'done' 'echo "${0##*/} done: $((2 + 3 * 4))"' > sizes.sh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type `cat sizes.sh` Sleep 400ms Enter Sleep 3000ms
Type `dash sizes.sh` Sleep 400ms Enter Sleep 2s
Type `psh sizes.sh` Sleep 400ms Enter Sleep 2s
Sleep 2s

Hide
Source docs/demo/features/_end.tape
