# Records docs/demo/features/completion-specs.gif: psh.complete: a spec with subcommands, flags, descriptions and values.
# Run from the repo root: make demos TAPES=docs/demo/features/completion-specs.tape

Output docs/demo/features/completion-specs.gif
Source docs/demo/features/_setup.tape

Hide
Type `printf '%s\n' 'psh.command("deploy", function(args) print("deploy " .. table.concat(args, " ")) end)' 'psh.complete("deploy", {' '  files = false,' '  flags = { { short = "v", long = "verbose", desc = "say more" },' '    { long = "env", files = false, arg = { "staging", "production" } } },' '  subcommands = { up = { desc = "start the service" },' '                  down = { desc = "stop the service" } },' '})' > .config/pumice/config.lua` Enter
Type "clear" Enter
Sleep 500ms
Show

Type `cat ~/.config/pumice/config.lua` Sleep 400ms Enter Sleep 3500ms
Hide
Type "clear" Enter
Sleep 300ms
Show
Type "psh" Enter Sleep 1500ms
Type "deploy " Sleep 400ms Tab Sleep 2000ms Ctrl+C Sleep 300ms Ctrl+U Sleep 300ms Ctrl+U Sleep 400ms
Type "deploy -" Sleep 400ms Tab Sleep 2000ms Ctrl+C Sleep 300ms Ctrl+U Sleep 300ms Ctrl+U Sleep 400ms
Type "deploy --env " Sleep 400ms Tab Sleep 2000ms Ctrl+C Sleep 300ms Ctrl+U Sleep 300ms Ctrl+U Sleep 400ms
Type "deploy --env st" Sleep 400ms Tab Sleep 800ms Type " up" Sleep 400ms Enter Sleep 2000ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
