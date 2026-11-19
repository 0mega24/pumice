# XCU 2.9.4.3: no match gives status 0 and runs nothing.
false
case x in y) echo no ;; esac
echo $?
