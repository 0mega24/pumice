# Records docs/demo/features/completion.gif: Tab completion: folders, variables, git branches, and flags with descriptions from the shipped specs.
# Run from the repo root: make demos TAPES=docs/demo/features/completion.tape

Output docs/demo/features/completion.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' "PS1='%B%F{12}%c %F{15}\$%f%b '" > .pshrc` Enter
Type `mkdir -p projects/pumice projects/quarry && touch notes.txt && git init -q repo && cd repo && git commit -q --allow-empty -m init && git branch feature-docs && git branch fix-prompt` Enter
Type `psh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type "cd ../pro" Sleep 500ms Tab Sleep 1000ms Tab Sleep 2500ms Ctrl+C Sleep 300ms Ctrl+U Sleep 300ms Ctrl+U Sleep 500ms
Type "echo $HO" Sleep 500ms Tab Sleep 1500ms Ctrl+C Sleep 300ms Ctrl+U Sleep 300ms Ctrl+U Sleep 500ms
Type "git sw" Sleep 400ms Tab Sleep 1200ms Tab Sleep 2500ms Ctrl+C Sleep 300ms Ctrl+U Sleep 300ms Ctrl+U Sleep 500ms
Type "ssh -" Sleep 400ms Tab Sleep 3000ms Ctrl+C Sleep 300ms Ctrl+U Sleep 300ms Ctrl+U Sleep 500ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
