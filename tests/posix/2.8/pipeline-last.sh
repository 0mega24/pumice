# XCU 2.8.2: pipeline status is that of the last command.
false | true
echo $?
true | false
echo $?
