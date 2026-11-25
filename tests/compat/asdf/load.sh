. "${0%/*}/../fixtures/asdf"
. "$ASDF_DIR/asdf.sh"
echo "status $?"
type asdf >/dev/null && echo asdf-defined
echo "$PATH" | tr : '\n' | sed "s|^$ASDF_DIR|asdf|; s|$HOME|~|" | head -2
asdf --version
