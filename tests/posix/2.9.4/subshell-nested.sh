# A subshell in a subshell whose text has a lone quote or parenthesis (XCU 2.9.4.1).
((echo a # don't )
) | cat)
((cat <<END
it's
END
) | cat); ((echo '(' ')' "))") | cat)
((echo b # it's
) | cat); echo '))'
