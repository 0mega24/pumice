# wait: a bad operand or option gives 2 and an error message.
wait abc; echo "word $?"
wait ''; echo "empty $?"
wait -1; echo "option $?"
