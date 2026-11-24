# File type qualifiers, `N`, and several qualifiers together.
mkdir d
touch f.txt x.sh d/in
chmod +x x.sh
ln -s f.txt l.txt
echo *(.)
echo *(/)
echo *(@)
echo *(*)
echo *(N.)
echo nomatch*(N)
echo [a-z]*(.N)
echo d/*(.)
for f in *.txt(.); do echo "file $f"; done
