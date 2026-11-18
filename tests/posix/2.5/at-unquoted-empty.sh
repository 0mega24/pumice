# XCU 2.5.2: with the default IFS, an empty unquoted parameter gives no field.
set -- a '' b
printf '[%s]' $@; echo
printf '[%s]' $*; echo
