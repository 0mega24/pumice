# Records docs/demo/features/agent-errors.gif: psh --agent: strict defaults and one JSON line for each error.
# Run from the repo root: make demos TAPES=docs/demo/features/agent-errors.tape

Output docs/demo/features/agent-errors.gif
Source docs/demo/features/_setup.tape

Hide
Type "clear" Enter
Sleep 500ms
Show

Type `psh --agent -c 'echo ok; false; echo unreachable'; echo "exit $?" ` Sleep 400ms Enter Sleep 2s
Type `psh --agent -c 'echo "open'` Sleep 400ms Enter Sleep 2s
Type `psh --agent -c 'echo $nothing'` Sleep 400ms Enter Sleep 2s
Type `psh --agent -c 'ls /nope'` Sleep 400ms Enter Sleep 2s
Sleep 2s

Hide
Source docs/demo/features/_end.tape
