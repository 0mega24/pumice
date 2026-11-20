# XCU ulimit: -a writes one line for each limit, name first and the value last.
ulimit -n 64
ulimit -a | grep -c .
ulimit -a | grep nofiles
ulimit -Ha | grep nofiles
ulimit -Sn 32
ulimit -a | grep nofiles
ulimit -Ha | grep nofiles
