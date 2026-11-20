# dash echo: \c stops all output, also the newline and the arguments after it.
PATH=/nonexistent
echo 'one\ctwo' three; echo
echo one 'two\c' three; echo
echo 'a\0101\c' x; echo
