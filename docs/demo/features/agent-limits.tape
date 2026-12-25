# Records docs/demo/features/agent-limits.gif: agent limits: a run timeout, a command timeout and an output cap.
# Run from the repo root: make demos TAPES=docs/demo/features/agent-limits.tape

Output docs/demo/features/agent-limits.gif
Source docs/demo/features/_setup.tape

Hide
Type "clear" Enter
Sleep 500ms
Show

Type `psh --agent --timeout 1 -c 'sleep 5'; echo "exit $?" ` Sleep 400ms Enter Sleep 4000ms
Type `psh --agent --cmd-timeout 1 -c 'sleep 3'` Sleep 400ms Enter Sleep 4000ms
Hide
Type "clear" Enter
Sleep 300ms
Show
Type `psh --agent --max-output 20 -c 'seq 100000'` Sleep 400ms Enter Sleep 2s
Sleep 2s

Hide
Source docs/demo/features/_end.tape
