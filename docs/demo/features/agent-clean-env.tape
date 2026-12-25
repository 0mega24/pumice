# Records docs/demo/features/agent-clean-env.gif: psh --agent --clean-env: only PATH, HOME, LANG, TERM and the names you list.
# Run from the repo root: make demos TAPES=docs/demo/features/agent-clean-env.tape

Output docs/demo/features/agent-clean-env.gif
Source docs/demo/features/_setup.tape

Hide
Type `export API_TOKEN=s3cr3t GREETING=hi` Enter
Type "clear" Enter
Sleep 500ms
Show

Type `psh --agent -c 'env | grep -c .'` Sleep 400ms Enter Sleep 2s
Type `psh --agent --clean-env -c 'env | cut -d= -f1'` Sleep 400ms Enter Sleep 2s
Type `psh --agent --clean-env --env GREETING -c 'echo $GREETING ${API_TOKEN:-no token}'` Sleep 400ms Enter Sleep 2s
Sleep 2s

Hide
Source docs/demo/features/_end.tape
