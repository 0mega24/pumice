# Records docs/demo/features/restricted-dropins.gif: drop-in files in restricted.d: one profile per file, and a bad file stops the start.
# Run from the repo root: make demos TAPES=docs/demo/features/restricted-dropins.tape

Output docs/demo/features/restricted-dropins.gif
Source docs/demo/features/_setup.tape

Hide
Type `w=$(mktemp -d -p /var/tmp) && cd "$w" && mkdir docs && echo "fix: the parser" > docs/notes.txt && echo "buy milk" > docs/todo.txt && cd docs` Enter
Type `export PSH_TEST_POLICY_ROOT="$w/policy" && mkdir -m 755 "$w/policy" "$w/policy/restricted.d"` Enter
Type `printf '%s\n' '[profile.docs]' "commands = [{ path = '/run/current-system/sw/bin/grep', args = ['*'] }, { path = '/run/current-system/sw/bin/cat', args = ['*'] }, { path = '/run/current-system/sw/bin/ls', args = ['*'] }]" "paths = { read = ['/nix/store', '$PWD'] }" "env = { set = { PATH = '/run/current-system/sw/bin' } }" "layers = { landlock = 'required' }" > "$PSH_TEST_POLICY_ROOT/restricted.toml" && chmod 644 "$PSH_TEST_POLICY_ROOT/restricted.toml" ` Enter
Type `cd "$w/policy"` Enter
Type "clear" Enter
Sleep 500ms
Show

Type `printf '%s\n' '[profile.guest]' "commands = [{ path = '/run/current-system/sw/bin/ls', args = ['*'] }]" "paths = { read = ['/nix/store', '$w'] }" "env = { set = { PATH = '/run/current-system/sw/bin' } }" "layers = { tmp = 'shared' }" > restricted.d/20-guest.toml && chmod 644 restricted.d/20-guest.toml && stat -c '%A %n' restricted.toml restricted.d/*` Sleep 400ms Enter Sleep 3000ms
Type `psh --profile guest -c 'ls ../docs'` Sleep 400ms Enter Sleep 2000ms
Type `chmod 664 restricted.d/20-guest.toml; psh --profile guest -c ls` Sleep 400ms Enter Sleep 2500ms
Type `chmod 644 restricted.d/20-guest.toml; printf '[profile.docs]\n' > restricted.d/30-copy.toml; chmod 644 restricted.d/30-copy.toml; psh --profile docs -c ls` Sleep 400ms Enter Sleep 3000ms
Type `rm restricted.d/30-copy.toml; psh --profile guest -c 'ls ../docs'` Sleep 400ms Enter Sleep 2500ms
Sleep 2s

Hide
Type `cd / && rm -rf "${w:?}"` Enter
Sleep 300ms
Source docs/demo/features/_end.tape
