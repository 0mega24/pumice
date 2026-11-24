[ "$(print -P %n)" = "$(id -un)" ] && echo user
[ "$(print -P %M)" = "$(uname -n)" ] && echo host
host=$(uname -n)
[ "$(print -P %m)" = "${host%%.*}" ] && echo short
