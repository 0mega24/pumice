setopt Err_Exit
unsetopt errexit
false
echo kept
setopt noerrexit NO_GLOB
echo *
unsetopt noglob
setopt err_exit
echo on
false
echo not reached
