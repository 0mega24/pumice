# XCU 2.14 eval: no arguments, or only null ones, give status 0.
false
eval
echo "none=$?"
false
eval '' ''
echo "null=$?"
