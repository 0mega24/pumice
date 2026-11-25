. "${0%/*}/../fixtures/nvm"
nvm alias mine v18.2.0
nvm unalias mine
echo "status $?"
nvm unalias mine
echo "status $?"
