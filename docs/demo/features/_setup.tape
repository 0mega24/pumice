# The settings and the hidden setup that every tape of this folder starts with (`Source`). It runs the psh of
# target/debug in a new empty HOME, with the config folders of XDG under it, and a plain `$ ` prompt for bash.
# A tape ends with `Source docs/demo/features/_end.tape`, which removes that HOME.

Set Shell "bash"
Set FontSize 26
Set LineHeight 1.0
Set Padding 28
# Colors from the author's Ghostty config.
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 30ms
Set Width 1120
Set Height 640

Hide
Type `d=$(mktemp -d) && export USER=you LOGNAME=you PATH="$PWD/target/debug:$PATH" HOME="$d" XDG_CONFIG_HOME="$d/.config" XDG_DATA_HOME="$d/.local/share" XDG_STATE_HOME="$d/.local/state" XDG_RUNTIME_DIR="$d/run" PSH_TEST_POLICY_ROOT="$d/policy" && mkdir -p -m 700 "$XDG_CONFIG_HOME/pumice" "$XDG_DATA_HOME" "$XDG_RUNTIME_DIR" && mkdir -m 755 "$d/policy" && cd "$d" && PS1='$ ' && clear` Enter
