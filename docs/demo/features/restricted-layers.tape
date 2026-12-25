# Records docs/demo/features/restricted-layers.gif: the kernel layers: no network, a private /tmp, and Landlock for the programs too.
# Run from the repo root: make demos TAPES=docs/demo/features/restricted-layers.tape

Output docs/demo/features/restricted-layers.gif
Source docs/demo/features/_setup.tape

Hide
Type `w=$(mktemp -d -p /var/tmp) && cd "$w" && mkdir docs && echo "fix: the parser" > docs/notes.txt && echo "buy milk" > docs/todo.txt && cd docs` Enter
Type `printf '%s\n' '[profile.box]' "commands = [{ path = '/run/current-system/sw/bin/curl', args = ['*'] }, { path = '/run/current-system/sw/bin/ls', args = ['*'] }, { path = '/run/current-system/sw/bin/touch', args = ['*'] }, { path = '/run/current-system/sw/bin/cat', args = ['*'] }]" "paths = { read = ['/nix/store', '/etc/ssl', '/tmp', '$PWD'], write = ['/tmp'] }" "env = { set = { PATH = '/run/current-system/sw/bin' } }" "layers = { net = false, tmp = 'private', landlock = 'required' }" > "$PSH_TEST_POLICY_ROOT/restricted.toml" && chmod 644 "$PSH_TEST_POLICY_ROOT/restricted.toml" ` Enter
Type "clear" Enter
Sleep 500ms
Show

Type `sed "s|$w|/srv|g" "$PSH_TEST_POLICY_ROOT/restricted.toml"` Sleep 400ms Enter Sleep 3500ms
Hide
Type "clear" Enter
Sleep 300ms
Show
Type `psh --profile box -c 'curl -sS -m 3 http://1.1.1.1'` Sleep 400ms Enter Sleep 3000ms
Type `psh --profile box -c 'touch /tmp/only-mine; ls /tmp'` Sleep 400ms Enter Sleep 2s
Type `ls /tmp/only-mine` Sleep 400ms Enter Sleep 2s
Type `psh --profile box -c 'cat /etc/passwd'` Sleep 400ms Enter Sleep 2s
Sleep 2s

Hide
Type `cd / && rm -rf "${w:?}"` Enter
Sleep 300ms
Source docs/demo/features/_end.tape
