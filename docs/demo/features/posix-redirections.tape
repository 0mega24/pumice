# Records docs/demo/features/posix-redirections.gif: here-documents, noclobber, >| and descriptor copies.
# Run from the repo root: make demos TAPES=docs/demo/features/posix-redirections.tape

Output docs/demo/features/posix-redirections.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' 'cat <<EOF' 'Dear $USER,' 'your shell is ${0##*/}.' 'EOF' > letter.sh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type `cat letter.sh` Sleep 400ms Enter Sleep 2500ms
Type `psh letter.sh` Sleep 400ms Enter Sleep 2s
Type `psh -c 'set -C; echo one > f; echo two > f; echo three >| f; cat f'` Sleep 400ms Enter Sleep 2s
Type `psh -c 'ls /nope 2>&1 >/dev/null | wc -l'` Sleep 400ms Enter Sleep 2s
Sleep 2s

Hide
Source docs/demo/features/_end.tape
