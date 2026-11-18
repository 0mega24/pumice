# XCU 2.7: exec with a command applies the redirections to it.
echo b >g; exec cat <g
