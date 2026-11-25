. "${0%/*}/../fixtures/nvm"
nvm which v20.1.0 | sed "s|$HOME||"
nvm which v18 | sed "s|$HOME||"
