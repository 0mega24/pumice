# XCU 2.9.5: a definition in a substitution is used in the same substitution.
echo $(f() { echo in; }; f)
echo `g() { echo bq; }; g`
