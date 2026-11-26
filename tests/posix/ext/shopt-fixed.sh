# A name of `shopt` with a fixed value keeps it: a change to the other value fails (0037). bash
# changes these names.
shopt -s progcomp; echo $?
shopt -u progcomp; echo $?
shopt -s hostcomplete; echo $?
shopt -p hostcomplete progcomp; echo $?
