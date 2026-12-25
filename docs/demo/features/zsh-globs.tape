# Records docs/demo/features/zsh-globs.gif: zsh recursive globs and glob qualifiers.
# Run from the repo root: make demos TAPES=docs/demo/features/zsh-globs.tape

Output docs/demo/features/zsh-globs.gif
Source docs/demo/features/_setup.tape

Hide
Type `mkdir w && cd w && mkdir -p src/net docs && touch src/a.rs src/net/b.rs docs/x.md && sleep 1 && touch src/net/new.rs` Enter
Type "clear" Enter
Sleep 500ms
Show

Type `psh -c 'echo **/*.rs'` Sleep 400ms Enter Sleep 2s
Type `psh -c 'echo *(/)'` Sleep 400ms Enter Sleep 2s
Type `psh -c 'echo **/*(.om[1,2])'` Sleep 400ms Enter Sleep 2s
Sleep 2s

Hide
Source docs/demo/features/_end.tape
