# Records docs/demo/features/agent-trace.gif: psh --agent --trace: one JSON line for each command, readable with |>.
# Run from the repo root: make demos TAPES=docs/demo/features/agent-trace.tape

Output docs/demo/features/agent-trace.gif
Source docs/demo/features/_setup.tape

Hide
Type "clear" Enter
Sleep 500ms
Show

Type `psh --agent --trace t.jsonl -c 'cd /usr; echo hi; false || true'` Sleep 400ms Enter Sleep 2s
Type `cat t.jsonl` Sleep 400ms Enter Sleep 3000ms
Hide
Type "clear" Enter
Sleep 300ms
Show
Type `psh -c 'open t.jsonl |> select argv cwd status'` Sleep 400ms Enter Sleep 3500ms
Sleep 2s

Hide
Source docs/demo/features/_end.tape
