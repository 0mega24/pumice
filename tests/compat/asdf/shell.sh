. "${0%/*}/../fixtures/asdf"
ASDF_DIR=$PUMICE_ASDF
. "$PUMICE_ASDF/asdf.sh"
asdf shell fake 1.0.0
echo "ASDF_FAKE_VERSION=$ASDF_FAKE_VERSION"
