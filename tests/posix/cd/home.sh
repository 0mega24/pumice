# XCU cd: with no operand cd goes to HOME.
base=$PWD
mkdir h
HOME=$base/h
cd
echo "${PWD#"$base"}"
cd "$base"
cd ""
echo "$? ${PWD#"$base"}"
