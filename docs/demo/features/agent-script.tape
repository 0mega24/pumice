# Records docs/demo/features/agent-script.gif: a workflow: an agent runs a script with limits, and |> reads its errors and its trace.
# Run from the repo root: make demos TAPES=docs/demo/features/agent-script.tape

Output docs/demo/features/agent-script.gif
Source docs/demo/features/_setup.tape

Hide
Type `mkdir w && cd w && mkdir src && echo "int main(){}" > src/main.c && touch src/util.c` Enter
Type `printf '%s\n' 'echo "sources: $(ls src | wc -l)"' 'seq 100000' 'grep -q TODO src/main.c' 'echo "no TODO left"' > check.sh` Enter
Type "clear" Enter
Sleep 500ms
Show

Type `cat check.sh` Sleep 400ms Enter Sleep 2500ms
Type `psh --agent --cmd-timeout 10 --max-output 20 --trace trace.jsonl check.sh 2> errors.jsonl; echo "exit $?"` Sleep 400ms Enter Sleep 3000ms
Hide
Type "clear" Enter
Sleep 300ms
Show
Type `psh -c "grep '^{' errors.jsonl |> from jsonl |> select kind status command"` Sleep 400ms Enter Sleep 3000ms
Type `psh -c 'open trace.jsonl |> sql "select argv, status from it"'` Sleep 400ms Enter Sleep 3500ms
Sleep 2s

Hide
Source docs/demo/features/_end.tape
