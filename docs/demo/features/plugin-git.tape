# Records docs/demo/features/plugin-git.gif: plugins from git: plugin add pins a commit in plugins.lock, and the shell never downloads by itself.
# Run from the repo root: make demos TAPES=docs/demo/features/plugin-git.tape

Output docs/demo/features/plugin-git.gif
Source docs/demo/features/_setup.tape

Hide
Type `mkdir -p src/hello/lua/hello` Enter
Type `printf '%s\n' 'return { name = "hello" }' > src/hello/plugin.lua && printf '%s\n' 'psh.command("hello", function(a) print("hello, " .. (a[1] or "world")) end)' > src/hello/lua/hello/init.lua` Enter
Type `git -C src/hello init -q && git -C src/hello add . && git -C src/hello -c user.name=you -c user.email=you@example.invalid commit -q -m v1 && git -C src/hello tag v1.0` Enter
Type `printf '%s\n' "psh.plugin(\"file://$HOME/src/hello\", { tag = \"v1.0\" })" > .config/pumice/config.lua` Enter
Type `printf '%s\n' "PS1='%B%F{12}%c %F{15}\$%f%b '" > .pshrc` Enter
Type "clear" Enter
Sleep 500ms
Show

Type "psh" Enter Sleep 2000ms
Type "plugin add file://$HOME/src/hello v1.0" Enter Sleep 2500ms
Type "plugin list" Enter Sleep 1500ms
Type "cat ~/.config/pumice/plugins.lock" Enter Sleep 3000ms
Ctrl+L
Type "exec psh" Enter Sleep 1500ms
Type "hello pumice" Enter Sleep 2000ms
Sleep 2s

Hide
Ctrl+C
Sleep 200ms
Ctrl+D
Sleep 500ms
Source docs/demo/features/_end.tape
