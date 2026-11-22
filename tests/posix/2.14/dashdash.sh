# XCU dot, exec: these special built-ins accept "--" as the end of the options (XBD 12.2).
echo 'echo dot' >d.sh
. -- ./d.sh
exec -- echo exec
