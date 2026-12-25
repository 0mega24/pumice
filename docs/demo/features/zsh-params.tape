# Records docs/demo/features/zsh-params.gif: zsh parameter flags, float arithmetic, print, ${+name} and always.
# Run from the repo root: make demos TAPES=docs/demo/features/zsh-params.tape

Output docs/demo/features/zsh-params.gif
Source docs/demo/features/_setup.tape

Hide
Type "clear" Enter
Sleep 500ms
Show

Type `psh -c 'v=hello; a=(x y z); echo ${(U)v} ${(j:,:)a}'` Sleep 400ms Enter Sleep 2s
Type `psh -c 'echo $((3.0 / 2)) $((2 ** 0.5))'` Sleep 400ms Enter Sleep 2s
Type `psh -c 'x=1; echo ${+x} ${+nope}; print -l one two'` Sleep 400ms Enter Sleep 2s
Type `psh -c '{ false; } always { echo clean up; }'; echo "status $?" ` Sleep 400ms Enter Sleep 2s
Sleep 2s

Hide
Source docs/demo/features/_end.tape
