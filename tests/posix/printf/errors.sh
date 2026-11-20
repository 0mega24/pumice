# XCU printf: a bad number gives status 1 after the output; a bad format or option gives status 2.
PATH=/nonexistent
printf '%d\n' abc 2>/dev/null
echo "s=$?"
printf '%d %d\n' 12x 3 2>/dev/null
echo "s=$?"
printf '%d\n' '' 
echo "s=$?"
printf '%z\n' 1 2>/dev/null
echo "z=$?"
printf 'a%zb' 1 2>/dev/null
echo "z=$?"
printf '%5%\n' 2>/dev/null
echo "pct=$?"
printf '%' 2>/dev/null
echo "end=$?"
printf 2>/dev/null
echo "none=$?"
printf -x 2>/dev/null
echo "opt=$?"
printf '%d\n' 0x 2>/dev/null
echo "hex=$?"
