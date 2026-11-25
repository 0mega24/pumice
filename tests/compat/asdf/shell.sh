. "${0%/*}/../fixtures/asdf"
. "$ASDF_DIR/asdf.sh"
asdf shell fake 1.0.0
echo "ASDF_FAKE_VERSION=$ASDF_FAKE_VERSION"
