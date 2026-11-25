setopt SHARE_HISTORY APPEND_HISTORY INC_APPEND_HISTORY HIST_REDUCE_BLANKS
echo $?
unsetopt HIST_IGNORE_DUPS HIST_IGNORE_SPACE
setopt HIST_IGNORE_DUPS hist_ignore_space
setopt | grep '^histignore'
setopt nohistignoredups
setopt | grep '^histignore'
unsetopt HIST_IGNORE_SPACE
setopt | grep -c '^histignore'
