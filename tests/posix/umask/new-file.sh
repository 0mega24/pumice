# XCU 2.7.2: a redirection creates a file with mode 0666 minus the umask.
umask 027
: >g
ls -l g | cut -c1-10
