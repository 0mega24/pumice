# Evidence for 0041 (plugins): add from a local repository, list, the lock file, a lazy command, an update to a new commit, a plugin that is not installed, a load error, and remove. Record: docs/evidence/record.sh c6-plugins

Output target/evidence/c6-plugins.gif
Output target/evidence/c6-plugins.txt

Set Shell "bash"
Set FontSize 22
Set LineHeight 1.0
Set Width 1240
Set Height 1000
Set Padding 28
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 30ms

Hide
Type `export PATH="$PWD/target/debug:$PATH" HOME=/tmp/psh-c6-plugins && export XDG_CONFIG_HOME="$HOME/config" XDG_DATA_HOME="$HOME/data" U=file:///tmp/psh-c6-plugins/up && mkdir -p "$HOME/config/pumice" "$HOME/up/lua/hello" "$HOME/bad/lua/bad" && cd "$HOME"` Enter
Type `git config --global user.name t; git config --global user.email t@example.invalid; git config --global init.defaultBranch main; git config --global advice.detachedHead false` Enter
Type `echo 'return { name = "hello", lazy = { commands = { "hello" } } }' > up/plugin.lua` Enter
Type `echo 'io.write("(loads) ") psh.command("hello", function(a) print("hello", a[1]) end)' > up/lua/hello/init.lua` Enter
Type `git init -q up; git -C up add .; git -C up commit -qm one` Enter
Type `echo 'return { name = "bad" }' > bad/plugin.lua; echo 'error("boom")' > bad/lua/bad/init.lua` Enter
Type `clear` Enter
Show

# Add and list work in every mode; the lock file has the commit.
Type `psh -c 'plugin add $U; plugin list'` Sleep 300ms Enter Sleep 1500ms
Type "cat config/pumice/plugins.lock" Enter Sleep 1200ms

# A folder with an error, a plugin that is not installed, and the lazy one.
Type `cat > config/pumice/config.lua <<'EOF'` Enter
Type `psh.plugin("file:///tmp/psh-c6-plugins/up")` Enter
Type `psh.plugin("~/bad")` Enter
Type `psh.plugin("github.com/owner/other", { tag = "v1.2" })` Enter
Type `EOF` Enter Sleep 500ms
Type "clear; cat config/pumice/config.lua; env -u PS1 psh" Sleep 300ms Enter Sleep 1500ms

# The first use loads the plugin; the second does not.
Type "hello one" Enter Sleep 1200ms
Type "hello two" Enter Sleep 1200ms

# Update takes the new commit.
Type "git -C up commit -q --allow-empty -m two; plugin update; plugin list" Enter Sleep 1500ms
Type "plugin remove hello; plugin list; plugin remove hello" Enter Sleep 1500ms

Hide
Ctrl+D Sleep 500ms
Type `cd / && rm -rf /tmp/psh-c6-plugins` Enter Sleep 500ms
