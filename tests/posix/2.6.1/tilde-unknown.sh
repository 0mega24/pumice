# XCU 2.6.1: an unknown user leaves the word as it is.
HOME=/h
echo ~nosuchuser_xyz ~nosuchuser_xyz/a ~+ ~-
x=~nosuchuser_xyz:~/a; echo "$x"
