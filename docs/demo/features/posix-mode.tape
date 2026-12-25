# Records docs/demo/features/posix-mode.gif: psh --posix turns every extension off, as dash would fail.
# Run from the repo root: make demos TAPES=docs/demo/features/posix-mode.tape

Output docs/demo/features/posix-mode.gif
Source docs/demo/features/_setup.tape

Hide
Type "clear" Enter
Sleep 500ms
Show

Type `psh --pure -c 'echo {a,b}; a=(1 2); echo ${a[1]}'` Sleep 400ms Enter Sleep 2s
Type `psh --pure --posix -c 'echo {a,b}; echo ok'` Sleep 400ms Enter Sleep 2s
Type `psh --pure --posix -c 'a=(1 2); echo ${a[0]}'` Sleep 400ms Enter Sleep 2s
Type `psh --pure --posix -c '[[ a == a ]]'` Sleep 400ms Enter Sleep 2s
Sleep 2s

Hide
Source docs/demo/features/_end.tape
