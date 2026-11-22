# XBD 12.2 guideline 10: "exec --" with no command only applies the redirections.
exec -- 3>&1
echo ok >&3
