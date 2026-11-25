. "${0%/*}/../fixtures/nvm"
echo v18.2.0 >.nvmrc
mkdir sub
cd sub
nvm_find_nvmrc | sed "s|$HOME||"
nvm use >out
sed "s|$HOME||" out
node
