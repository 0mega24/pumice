# XCU 2.6.1: in an assignment only an unquoted colon starts a tilde-prefix.
HOME=/h
x=a:~:~/b:"~":~"":\~:a~:~:
echo "$x"
y=$(echo ~):~
echo "$y"
z=~ w=~/a:~
echo "$z $w"
