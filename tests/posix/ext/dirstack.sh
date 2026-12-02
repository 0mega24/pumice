# The directory stack changes only when the whole change worked; folder, operand and tilde rules.
exec 2>/dev/null
base=$PWD
mkdir -p p p/+1 q s/+1
hash -d x="$base/q"
rel() { echo "[${PWD#"$base"}]"; }
st() { dirs -p | sed "s|$base|B|" | tr '\n' ' '; echo; }
setup() { cd "$base" && dirs -c && pushd p >/dev/null; }

# A read-only OLDPWD makes the change fail: the stack stays as it was.
setup
(readonly OLDPWD; pushd ../q; echo $?; st)
(readonly OLDPWD; popd; echo $?; st)
# A folder that the search finds (also in CDPATH) wins over `cd +N`; `pushd +N` is always the stack.
(CDPATH=$base/s; cd +1 >/dev/null; rel; st)
(pushd +1 >/dev/null; rel; st)
# Only an operand that is exactly ~ and digits is a stack entry or a named directory.
cd "$base"
(HOME='~x'; cd; echo $?)
(OLDPWD='~x'; cd - >/dev/null; echo $?)
(cd '~x'; echo $?)
(d='~x'; cd "$d"; echo $?)
(cd ~x; rel)
# Bad operands.
cd "$base"; dirs -c
(pushd ''; echo $?; st)
cd p; cd ..
(pushd - | sed "s|$base|B|g")
(pushd - >/dev/null; rel; st)
setup
(popd '~1'; echo $?)
(dirs word; echo $?)
(dirs -l word; echo $?)
# `popd +N` and `popd -N` write the stack, too.
setup
pushd ../q >/dev/null
(popd +1 | sed "s|$base|B|g")
(popd -0 | sed "s|$base|B|g")
# No current folder (removed, PWD unset): pushd fails and stores nothing, as in bash.
cd "$base"; dirs -c
mkdir gone
(cd gone && rmdir ../gone && unset PWD && pushd "$base"; echo $?; popd; echo $?)
