# XCU 2.9.4.4: the status of if is that of the body that ran, or 0 when no body ran.
false; if false; then :; fi; echo $?
if true; then false; fi; echo $?
if false; then :; elif false; then :; else (exit 3); fi; echo $?
if false; then :; elif true; then echo elif; fi
if (exit 2); then :; else echo $?; fi
