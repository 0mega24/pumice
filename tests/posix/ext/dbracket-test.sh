# The unary operators, `-v` and `-o`, in `[[ ]]` and in `test`.
cd "$TMP"; : > f; mkdir d; ln -s f l; a=(x '' [4]=y); declare -A m=([k]=v [a b]=w); s=1; e=
[[ -e f && -f f && -d d && -L l && -h l && -r f && -w f && ! -x f && ! -s f && ! -d nosuch ]]; echo $?
[[ f -ef l && ! f -ef d ]]; echo $?; [[ f -nt nosuch && nosuch -ot f ]]; echo $?
v() { [[ -v $1 ]]; printf $?; test -v "$1"; printf $?; [ ! -v "$1" ]; echo $?; }
v s; v e; v nosuch; v a; v 'a[1]'; v 'a[2]'; v 'a[-1]'; v 'a[1+3]'; v 'a[s]'; v 'a[@]'; v 'm[k]'; v 'm[no]'
v 'm[a b]'; v m; v 'nosuch[0]'; v 'nosuch[@]'; v 's[0]'; v 's[1]'; v '1x'; v 'm[k]z'
k='a b'; [[ -v m[$k] && -v m["a b"] && ! -v m[k2] ]]; echo $?; test -v 'm[$k]'; echo $?; test -v 'm["k"]'; echo $?
set -- one; [[ -v 1 && ! -v 2 ]]; echo $?
o() { [[ -o $1 ]]; printf $?; test -o "$1"; printf $?; test a -a -o "$1"; echo $?; }
o noglob; set -f; o noglob; set +f; o nosuch
test -o; echo $?; test x -o ''; echo $?; test '' -o ''; echo $?; test -v; echo $?
# A quoted or expanded subscript expands; one that is in the source has expanded already.
b=(5 6) n=1; declare -A d=([foo]=1 ['a$b']=1 ['it"s']=1); k=foo q='a$b' r='it"s' p='d[$k]'
[[ -v 'b[$n]' ]]; echo $?; [[ -v 'd["foo"]' ]]; echo $?; [[ -v 'd[${k}]' ]]; echo $?; [[ -v $p && -v "$p" ]]; echo $?
[[ -v d[$q] && -v d[$r] && -v d[$k] ]]; echo $?; [[ -v d['$k'] ]]; echo $?; [[ -v "d[$k]" ]]; echo $?
test -v 'b[$n]'; echo $?; test -v 'd["foo"]'; echo $?; test -v "d[$q]"; echo $?; [[ -v 'b[$no]' ]]; echo $?
