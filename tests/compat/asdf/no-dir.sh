# bash and zsh find their own directory; a shell that is neither needs ASDF_DIR.
. "${0%/*}/../fixtures/asdf"
unset BASH_VERSION ASDF_DIR
. "$PUMICE_ASDF/asdf.sh" 2>/dev/null
echo "status $?"
ASDF_DIR=/nonexistent
. "$PUMICE_ASDF/asdf.sh" 2>/dev/null
echo "status $?"
