# Records docs/demo/features/restricted-ssh.gif: an ssh forced command: psh checks SSH_ORIGINAL_COMMAND as plain words before anything runs.
# Run from the repo root: make demos TAPES=docs/demo/features/restricted-ssh.tape

Output docs/demo/features/restricted-ssh.gif
Source docs/demo/features/_setup.tape

Hide
Type `w=$(mktemp -d -p /var/tmp) && cd "$w" && mkdir docs && echo "fix: the parser" > docs/notes.txt && echo "buy milk" > docs/todo.txt && cd docs` Enter
Type `printf '%s\n' '[profile.backup]' 'match = { ssh_command = true }' "commands = [{ path = '/run/current-system/sw/bin/ls', args = ['*'] }, { path = '/run/current-system/sw/bin/cat', args = ['*.txt'] }]" "paths = { read = ['/nix/store', '$PWD'] }" "env = { set = { PATH = '/run/current-system/sw/bin' } }" "layers = { landlock = 'required' }" > "$PSH_TEST_POLICY_ROOT/restricted.toml" && chmod 644 "$PSH_TEST_POLICY_ROOT/restricted.toml" ` Enter
Type `printf '%s\n' 'command="psh --restricted",restrict ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAI... backup@laptop' > ../authorized_keys` Enter
Type `export SSH_CONNECTION='192.0.2.7 50122 192.0.2.1 22'` Enter
Type "clear" Enter
Sleep 500ms
Show

Type `cat ../authorized_keys` Sleep 400ms Enter Sleep 2500ms
Type `sed "s|$w|/srv|g" "$PSH_TEST_POLICY_ROOT/restricted.toml"` Sleep 400ms Enter Sleep 3500ms
Hide
Type "clear" Enter
Sleep 300ms
Show
Type `SSH_ORIGINAL_COMMAND='ls' psh --restricted` Sleep 400ms Enter Sleep 2s
Type `SSH_ORIGINAL_COMMAND='cat todo.txt' psh --restricted` Sleep 400ms Enter Sleep 2s
Type `SSH_ORIGINAL_COMMAND='cat /etc/passwd' psh --restricted` Sleep 400ms Enter Sleep 2s
Type `SSH_ORIGINAL_COMMAND='ls; cat notes.txt' psh --restricted` Sleep 400ms Enter Sleep 2s
Type `SSH_ORIGINAL_COMMAND='cat $HOME/.ssh/id_ed25519' psh --restricted` Sleep 400ms Enter Sleep 2s
Sleep 2s

Hide
Type `cd / && rm -rf "${w:?}"` Enter
Sleep 300ms
Source docs/demo/features/_end.tape
