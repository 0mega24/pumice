# Records docs/demo/features/rpsh.gif: a shell named rpsh-NAME is restricted to the profile NAME, for a login shell set with chsh.
# Run from the repo root: make demos TAPES=docs/demo/features/rpsh.tape

Output docs/demo/features/rpsh.gif
Source docs/demo/features/_setup.tape

Hide
Type `w=$(mktemp -d -p /var/tmp) && cd "$w" && mkdir docs && echo "fix: the parser" > docs/notes.txt && echo "buy milk" > docs/todo.txt && cd docs` Enter
Type `printf '%s\n' '[profile.docs]' "commands = [{ path = '/run/current-system/sw/bin/grep', args = ['*'] }, { path = '/run/current-system/sw/bin/cat', args = ['*'] }, { path = '/run/current-system/sw/bin/ls', args = ['*'] }]" "paths = { read = ['/nix/store', '$PWD'] }" "env = { set = { PATH = '/run/current-system/sw/bin' } }" "layers = { landlock = 'required' }" > "$PSH_TEST_POLICY_ROOT/restricted.toml" && chmod 644 "$PSH_TEST_POLICY_ROOT/restricted.toml" ` Enter
Type `ln -s "$(command -v psh)" ../rpsh-docs` Enter
Type "clear" Enter
Sleep 500ms
Show

Type `../rpsh-docs -c 'cat todo.txt'` Sleep 400ms Enter Sleep 2s
Type `../rpsh-docs -c 'rm todo.txt'` Sleep 400ms Enter Sleep 2s
Type `../rpsh-docs` Sleep 400ms Enter Sleep 2s
Sleep 2s

Hide
Type `cd / && rm -rf "${w:?}"` Enter
Sleep 300ms
Source docs/demo/features/_end.tape
