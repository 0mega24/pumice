. "${0%/*}/../fixtures/asdf"
ASDF_DIR=$PUMICE_ASDF
. "$PUMICE_ASDF/asdf.sh"
asdf plugin list
asdf list fake
asdf current
