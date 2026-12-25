# Records docs/demo/data.gif: the |> pipeline in psh (tables, SQL, a table theme, psh --ctl).
# Run from the repo root: make demos TAPES=docs/demo/data.tape
# Each table keeps only the processes this demo starts (ppid is the bash that runs psh), so no process of
# the host shows.
# Needs a monospace font that fontconfig finds (JetBrains Mono); without one, letters spread out.

Output docs/demo/data.gif

Set Shell "bash"
Set FontSize 26
Set LineHeight 1.0
Set Width 1120
Set Height 720
Set Padding 28
# Colors from the author's Ghostty config.
Set Theme {"name":"ghostty","background":"#141126","foreground":"#e4dfe9","cursor":"#e4dfe9","selection":"#5589b1","black":"#386b92","red":"#747b74","green":"#948c75","yellow":"#a37d5a","blue":"#529cbe","magenta":"#68949d","cyan":"#73b2c9","white":"#ca9561","brightBlack":"#5589b1","brightRed":"#929992","brightGreen":"#b3ab92","brightYellow":"#c39b77","brightBlue":"#72bbdf","brightMagenta":"#87b3bc","brightCyan":"#92d2ea","brightWhite":"#ebb580"}
Set TypingSpeed 30ms

Hide
Type `d=$(mktemp -d /tmp/psh.XXXX) && export PATH="$PWD/target/demo:$PATH" HOME="$d" XDG_CONFIG_HOME="$d/.config" XDG_RUNTIME_DIR="$d/run" && mkdir -m 700 -p "$XDG_CONFIG_HOME/pumice" "$XDG_RUNTIME_DIR" && cd "$d"` Enter
Type `printf '%s\n' 'psh.table.theme("dusk", { border = "heavy", styles = { table_border = "\27[35m", table_header = "\27[1;36m" } })' > "$XDG_CONFIG_HOME/pumice/config.lua" && printf '%s\n' "PS1='psh> '" > .pshrc && for t in 601 602 603; do sleep $t & done; clear` Enter
Type "psh" Enter
Sleep 1500ms
Type "clear" Enter
Sleep 500ms
Show

# ps gives the processes as rows: keep this demo's, three columns.
Type `ps |> where ppid == $PPID |> select pid name rss` Sleep 400ms Enter Sleep 2s
Ctrl+L

# | stays a plain byte pipe: sort is still /usr/bin/sort.
Type `printf '%s\n' b a | sort` Sleep 400ms Enter Sleep 1500ms
Ctrl+L

# SQLite on any table.
Type `ps |> sql "select name, count(*) n, sum(rss) / 1024 kb from it where ppid = $PPID group by 1 order by 2 desc"` Sleep 400ms Enter Sleep 2s
Ctrl+L

# psh --ctl reaches this shell: a variable now, and a table theme from config.lua at the next prompt.
Type `(psh --ctl set var GREETING hello >/dev/null &)` Sleep 400ms Enter Sleep 1s
Type `echo $GREETING` Sleep 400ms Enter Sleep 1500ms
Ctrl+L
Type `echo 'psh.table { theme = "dusk" }' >> ~/.config/pumice/config.lua` Sleep 400ms Enter Sleep 400ms
Type `(psh --ctl reload lua >/dev/null &)` Sleep 400ms Enter Sleep 1s
Type `ps |> where ppid == $PPID |> select pid name rss` Sleep 400ms Enter Sleep 2s

# The same table as markdown, to a pipe.
Ctrl+L
Type `ps |> where ppid == $PPID |> select pid name rss |> to md` Sleep 400ms Enter Sleep 2s

Ctrl+D
Hide
Type `kill $(jobs -p); cd / && rm -rf "${d:?}"` Enter
