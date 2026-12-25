# Records docs/demo/features/restricted-refusals.gif: what a restricted shell refuses: other programs, redirections, pipes, cd, substitutions, PATH and functions.
# Run from the repo root: make demos TAPES=docs/demo/features/restricted-refusals.tape

Output docs/demo/features/restricted-refusals.gif
Source docs/demo/features/_setup.tape

Hide
Type `w=$(mktemp -d -p /var/tmp) && cd "$w" && mkdir docs && echo "fix: the parser" > docs/notes.txt && echo "buy milk" > docs/todo.txt && cd docs` Enter
Type `printf '%s\n' '[profile.docs]' "commands = [{ path = '/run/current-system/sw/bin/grep', args = ['*'] }, { path = '/run/current-system/sw/bin/cat', args = ['*'] }, { path = '/run/current-system/sw/bin/ls', args = ['*'] }]" "paths = { read = ['/nix/store', '$PWD'] }" "env = { set = { PATH = '/run/current-system/sw/bin' } }" "layers = { landlock = 'required' }" > "$PSH_TEST_POLICY_ROOT/restricted.toml" && chmod 644 "$PSH_TEST_POLICY_ROOT/restricted.toml" ` Enter
Type "clear" Enter
Sleep 500ms
Show

Type `psh --profile docs -c 'rm notes.txt'` Sleep 400ms Enter Sleep 2s
Type `psh --profile docs -c 'cat notes.txt > copy.txt'` Sleep 400ms Enter Sleep 2s
Type `psh --profile docs -c 'grep fix notes.txt | cat'` Sleep 400ms Enter Sleep 2s
Type `psh --profile docs -c 'cd /etc'` Sleep 400ms Enter Sleep 2s
Type `psh --profile docs -c 'x=$(cat todo.txt)'` Sleep 400ms Enter Sleep 2s
Type `psh --profile docs -c 'PATH=/tmp'` Sleep 400ms Enter Sleep 2s
Type `psh --profile docs -c 'f() { ls; }'` Sleep 400ms Enter Sleep 2s
Sleep 2s

Hide
Type `cd / && rm -rf "${w:?}"` Enter
Sleep 300ms
Source docs/demo/features/_end.tape
