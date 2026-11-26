# `UID` and `EUID` of bash: the users of the process.
[ "$UID" = "$(id -ru)" ]; echo $?
[ "$EUID" = "$(id -u)" ]; echo $?
