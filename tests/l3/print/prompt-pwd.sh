mkdir -p a/b
cd a
top=${PWD%/a}
show() {
    s=$(print -P '[%d][%/] [%~][%c]')
    print -r -- ${s//$top/T}
}
show
PWD=/x; show
PWD=; show
PWD=rel; show
unset PWD; show
x=$(cd b; print -P %d); print -r -- ${x#$top}
show
HOME=$top; print -P '%~ %c'
cd b; print -P '%~ %c'
