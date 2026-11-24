
d=$(mktemp -d) && cd "$d" || exit 1
setopt noclobber
echo a >f
echo b >f 2>/dev/null
cat f
setopt clobber
echo c >f
cat f
setopt nounset
(echo $undefined_name) 2>/dev/null
echo after
cd / && rm -rf "$d"
