# An unknown flag in `${(..)..}` is an error when the expansion runs, not when the file is parsed.
echo start
if [ -n "${PSH_NO_SUCH-}" ]; then echo ${(%):-%x}; fi
echo skipped
(echo ${(%)x}) 2>/dev/null; echo "status $?"
echo end
