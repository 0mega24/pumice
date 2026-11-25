. "${0%/*}/../fixtures/sdkman"
sdk use java 21.0.2-tem
sdk current java
echo "$PATH" | tr : '\n' | sed "s|$HOME||" | head -1
echo "JAVA_HOME=${JAVA_HOME#$HOME}"
