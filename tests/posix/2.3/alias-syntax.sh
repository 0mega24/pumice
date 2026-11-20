# XCU 2.3.1: an alias value can hold syntax that a later word closes.
alias x='if true; then'
x echo yes; fi
