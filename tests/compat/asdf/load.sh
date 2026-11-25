. "${0%/*}/../fixtures/asdf"
ASDF_DIR=$PUMICE_ASDF
. "$PUMICE_ASDF/asdf.sh"
echo "status $?"
type asdf >/dev/null && echo asdf-defined
echo "$PATH" | tr : '\n' | sed "s|$HOME|~|; s|^$ASDF_DIR|asdf|" | head -2
asdf --version
