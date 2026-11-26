setopt hash_cmds; echo $?
unsetopt hashcmds; echo $?
setopt vi; echo $?
setopt | grep -c '^vi$'
unsetopt vi
setopt | grep -c '^vi$'
setopt emacs; echo $?
setopt kshglob; echo $?
case ab in @(a|z)b) echo group ;; *) echo plain ;; esac
setopt nonomatch; echo $?
echo *.nothing
(setopt nomatch; echo *.nothing) 2>/dev/null; echo $?
