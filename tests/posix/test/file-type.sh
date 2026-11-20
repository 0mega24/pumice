# XCU test: the file type and size tests on files, folders, links, a pipe and a device.
: >plain
: >empty-too
echo data >full
mkdir dir
ln -s plain link
ln -s missing broken
ln -s dir dirlink
mkfifo fifo
test -e plain; echo "e-file=$?"
test -e dir; echo "e-dir=$?"
test -e missing; echo "e-missing=$?"
test -e broken; echo "e-broken=$?"
test -e link; echo "e-link=$?"
test -e ""; echo "e-empty=$?"
test -f plain; echo "f-file=$?"
test -f dir; echo "f-dir=$?"
test -f link; echo "f-link=$?"
test -f missing; echo "f-missing=$?"
test -d dir; echo "d-dir=$?"
test -d dirlink; echo "d-dirlink=$?"
test -d plain; echo "d-file=$?"
test -d missing; echo "d-missing=$?"
test -h link; echo "h-link=$?"
test -h broken; echo "h-broken=$?"
test -h dirlink; echo "h-dirlink=$?"
test -h plain; echo "h-file=$?"
test -h missing; echo "h-missing=$?"
test -L link; echo "L-link=$?"
test -L broken; echo "L-broken=$?"
test -L plain; echo "L-file=$?"
test -s full; echo "s-full=$?"
test -s empty-too; echo "s-empty=$?"
test -s missing; echo "s-missing=$?"
test -p fifo; echo "p-fifo=$?"
test -p plain; echo "p-file=$?"
test -p missing; echo "p-missing=$?"
test -c /dev/null; echo "c-null=$?"
test -c plain; echo "c-file=$?"
test -c missing; echo "c-missing=$?"
test -b /dev/null; echo "b-null=$?"
test -b plain; echo "b-file=$?"
test -S plain; echo "S-file=$?"
test -S missing; echo "S-missing=$?"
test -S fifo; echo "S-fifo=$?"
test -f link -a -h link; echo "f-and-h=$?"
test ! -e missing; echo "not-e-missing=$?"
