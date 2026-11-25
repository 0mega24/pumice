. "${0%/*}/../fixtures/sdkman"
sdk offline enable
sdk default java 21.0.2-tem
echo "status $?"
readlink "$SDKMAN_DIR/candidates/java/current"
