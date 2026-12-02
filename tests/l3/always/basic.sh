# `{ list } always { list }`: the second list runs after the first, however it ends; the status is
# the first list's (zsh).
{ print -r -- body; } always { print -r -- always; }
{ false; } always { true; }
print -r -- $?
{ true; } always { false; }
print -r -- $?
f() { { return 3; } always { print -r -- cleanup; }; print -r -- not here; }
f; print -r -- $?
for i in 1 2; do { continue; } always { print -r -- c$i; }; print -r -- not here; done
{ { print -r -- in; false; } always { print -r -- inner; }; } always { print -r -- outer; }
(  { exit 4; } always { print -r -- on exit; } ); print -r -- $?
{ print -r -- a; } always { print -r -- b; } > /dev/null
print -r -- done
