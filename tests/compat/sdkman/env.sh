. "${0%/*}/../fixtures/sdkman"
echo 'java=21.0.2-tem' >.sdkmanrc
sdk env
echo "status $?"
sdk current java
