. "${0%/*}/../fixtures/asdf"
ASDF_DIR=$PUMICE_ASDF
. "$PUMICE_ASDF/asdf.sh"
echo "status $?"
type asdf | head -1
echo "$PATH" | tr : '\n' | sed "s|$HOME|~|; s|^$ASDF_DIR|asdf|" | head -2
asdf --version
