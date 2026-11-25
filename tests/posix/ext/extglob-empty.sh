# A group that matches the empty text in `${v/pattern/text}`, and groups with a `(` that is no group.
shopt -s extglob
for v in abc axbx xa '' ; do
    for p in '?(x)' '*(x)' '*([a])' '+(x|)' '!(x)' 'x' '*' 'b?(q)' '@()' '@(b|)' '!(*)'; do
        echo "$v $p ${v/$p/Y} ${v//$p/Y} ${v//$p/-} ${v/#$p/Y} ${v//$p}"
    done
done
set -- ab '' x; echo "${@/?(x)/Y}" "${@//*(x)/Y}"
v=abc; echo "${v/%?(x)/Y}" "${v//?(x)/<&>}"
mkdir docs; touch docs/r.md
for g in '@([(]x|docs)/r.md' '@(\(x|docs)/r.md' '@([)]x|docs)/r.md'; do echo $g; done
