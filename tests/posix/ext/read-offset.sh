# After `read` and `mapfile -n` on a file the offset is after the line: the next reader sees the rest.
# The first line is longer than a block of the shell, and `last` has no newline.
long=$(printf '%05000d' 7)
printf '%s\ntwo\\\nthree\n\0a\377b\nfive:six\nlast' "$long" >f
s() { printf '%s' "$? ${#a} [$a] "; }
rest() { tr '\0\377\n' '@#$'; echo; }
{ read -r a; read a; s; rest; } <f
{ read -r a; read -r a; s; read -r a; s; read -r a; read -rd : a; s; rest; } <f
{ mapfile -tn 2 a; printf "%s " "$? ${#a[@]} ${a[1]}"; read a; s; rest; } <f
unset a
# A copy of the descriptor, a subshell and a child share the offset.
exec 3<f 4<&3
read -r a <&3; read a <&4; s; (read -r a; s) <&3; "$SH" -c 'read -r a; printf "[%s] " "$a"' <&4; read -r a <&3; s; read a <&4; s; echo
exec 3<&- 4<&-
# A file that is open for writing too: a write goes where the read ended, with `>>` to the end.
printf 'one\ntwo\nthree\n' >g
{ read a; s; printf TWO >&0; read a; s; read a; s; } <>g; rest <g
{ read a; s; echo four >>g; read a; read a; s; read a; s; read a; s; echo; } <g
# The file is cut, then it grows, below the offset and past it.
{ read a; read a; s; echo x >g; read a; s; printf '%s\n' 1 2 3 4 5 6 >>g; read a; s; echo; } <g
# The shell that reads its script from the file, and a command that takes a line of it.
printf '%s\n' 'read a' 'line one' 'echo "[$a]"; head -c 5' 'four' 'mapfile -tn1 a' 'p q' 'echo "[$a]"' 'cat' 'echo no' >h
"$SH" <h
# A here-document, a file of /proc, a device.
{ read a; s; rest; } <<X
p q
r
X
{ read -r a b; s; read -r a b; s; echo; } </proc/sys/kernel/random/boot_id | sed 's/[0-9a-f]\{4,\}/N/g'
{ read -r a; s; echo; } </dev/null
# A trap that runs in a read reads the next line of the same file.
"$SH" -c 'trap "read b" USR1; { kill -s USR1 $$; read a; read c; paste -s; } <g; echo "[$a] [$b] [$c]"'
