# XCU cd: an empty operand, a read-only PWD or OLDPWD, and a non-folder before a dot-dot are errors.
>file
cd '' 2>/dev/null && echo empty ok || echo empty failed
cd -L ./file/../dev 2>/dev/null && echo dotdot ok || echo dotdot failed
cd -P -e . && echo e ok
(readonly PWD; cd / 2>/dev/null && echo pwd ok || echo pwd failed)
(cd /; readonly OLDPWD; cd - >/dev/null 2>&1 && echo oldpwd ok || echo oldpwd failed)
