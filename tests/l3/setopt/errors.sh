setopt nosuchoption 2>/dev/null
echo $?
setopt AUTO_CD
echo $?
setopt errexit
setopt | grep -c '^errexit$'
