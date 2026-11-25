. "${0%/*}/../fixtures/nvm"
nvm exec v18.2.0 node
nvm exec nosuch node
echo "status $?"
