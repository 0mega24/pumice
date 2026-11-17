# XCU 2.7.2: >| truncates; with noclobber off it is plain >.
echo a >f
echo b >|f
cat f
