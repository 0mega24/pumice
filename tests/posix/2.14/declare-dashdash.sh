# XCU 2.14: -- ends the options of export, readonly and unset.
export -- x=1
echo "$x"
readonly -- y=2
echo "$y"
unset -- x
echo "[${x-gone}]"
