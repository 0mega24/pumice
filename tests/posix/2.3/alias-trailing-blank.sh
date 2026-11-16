# XCU 2.3.1: a blank at the end of an alias value makes the next word eligible.
alias a='echo ' b=world
eval 'a b'
