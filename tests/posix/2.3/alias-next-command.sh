# A new alias works from the next complete command.
alias a='echo x'; a 2>/dev/null
echo $?
a
