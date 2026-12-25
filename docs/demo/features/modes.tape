# Records docs/demo/features/modes.gif: one shell, five modes: interactive, script, POSIX, agent and restricted, each for its job.
# Run from the repo root: make demos TAPES=docs/demo/features/modes.tape

Output docs/demo/features/modes.gif
Source docs/demo/features/_setup.tape

Hide
Type `w=$(mktemp -d -p /var/tmp) && cd "$w" && mkdir docs && echo "fix: the parser" > docs/notes.txt && echo "buy milk" > docs/todo.txt && cd docs` Enter
Type `printf '%s\n' '[profile.docs]' "commands = [{ path = '/run/current-system/sw/bin/grep', args = ['*'] }, { path = '/run/current-system/sw/bin/cat', args = ['*'] }, { path = '/run/current-system/sw/bin/ls', args = ['*'] }]" "paths = { read = ['/nix/store', '$PWD'] }" "env = { set = { PATH = '/run/current-system/sw/bin' } }" "layers = { landlock = 'required' }" > "$PSH_TEST_POLICY_ROOT/restricted.toml" && chmod 644 "$PSH_TEST_POLICY_ROOT/restricted.toml" ` Enter
Type `unset EDITOR` Enter
Type `printf '%s\n' "PS1='%B%F{12}%c %F{15}\$%f%b '" 'export EDITOR=vi' 'case $- in *i*) ;; *) return ;; esac' "alias ll='ls -l'" > ~/.pshrc` Enter
Type "clear" Enter
Sleep 500ms
Show

Type `psh -c 'echo "script: EDITOR=$EDITOR"; alias ll'` Sleep 400ms Enter Sleep 2s
Type `psh --posix -c 'echo "posix: no extensions"; a=(1)'` Sleep 400ms Enter Sleep 2s
Type `psh --agent -c 'echo "agent: no startup files, EDITOR=${EDITOR:-unset}"; false'` Sleep 400ms Enter Sleep 2s
Type `psh --profile docs -c 'cat notes.txt; rm notes.txt'` Sleep 400ms Enter Sleep 2s
Type "psh" Enter Sleep 1200ms
Type "echo interactive: $EDITOR; alias ll" Enter Sleep 2500ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Type `cd / && rm -rf "${w:?}"` Enter
Sleep 300ms
Source docs/demo/features/_end.tape
