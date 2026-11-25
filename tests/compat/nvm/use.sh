. "${0%/*}/../fixtures/nvm"
nvm current
nvm use v18.2.0
nvm current
node
nvm deactivate >out
sed "s|$HOME||" out
nvm current
nvm use v1
echo "status $?"
