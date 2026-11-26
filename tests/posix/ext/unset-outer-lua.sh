# Lua keeps a caller's local that it clears: only the `unset` built-in removes it (0038). `lua` runs
# in an interactive shell, here with an empty home.
env -u ENV HOME="$PWD" XDG_CONFIG_HOME="$PWD" XDG_DATA_HOME="$PWD" "$SH" -i -c '
g() { lua "psh.var.x = nil"; echo "g:${x-unset}"; x=g; }
f() { local x=f; g; echo "f:$x"; }
x=global; f; echo "global:$x"'
