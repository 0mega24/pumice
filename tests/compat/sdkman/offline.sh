. "${0%/*}/../fixtures/sdkman"
rm -r "$SDKMAN_DIR/candidates/java/21.0.2-tem"
sdk offline
sdk offline enable
sdk list java
