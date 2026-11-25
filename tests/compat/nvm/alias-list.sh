. "${0%/*}/../fixtures/nvm"
mkdir -p "$NVM_DIR/alias"
echo v18.2.0 >"$NVM_DIR/alias/mine"
nvm alias
