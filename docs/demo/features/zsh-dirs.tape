# Records docs/demo/features/zsh-dirs.gif: the zsh directory stack and named directories.
# Run from the repo root: make demos TAPES=docs/demo/features/zsh-dirs.tape

Output docs/demo/features/zsh-dirs.gif
Source docs/demo/features/_setup.tape

Hide
Type "clear" Enter
Sleep 500ms
Show

Type `psh -c 'pushd /usr >/dev/null; pushd /etc >/dev/null; dirs -v; popd'` Sleep 400ms Enter Sleep 2s
Type `psh -c 'hash -d logs=/var/log; cd ~logs; pwd'` Sleep 400ms Enter Sleep 2s
Sleep 2s

Hide
Source docs/demo/features/_end.tape
