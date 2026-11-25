. "${0%/*}/../fixtures/sdkman"
sdk offline enable
sdk home java 17.0.1-tem | sed "s|$HOME||"
echo
sdk home java 99
echo "status $?"
