# XCU 2.3.1: after an alias value that ends with a blank, the next word is checked in each place
# where a word can be: for, in and do words, case words and patterns, here-document delimiters and
# function definitions. A reserved word that the grammar expects there is not an alias.
alias f=' for ' w=' in ' in=' x '
f w in 1; do echo $x; done
alias forx='for x ' i='in 0' for=' ; do'
forx i a; do echo $x; done
forx for echo $x; done
alias c='case a in ' a=b p='(a)'
c a) echo 1-1;; a) echo 1-2;; esac
c p echo 2; esac
alias c='case a in x ' p=' |a) echo 3; esac'
c p
alias k=' cat << ' e=' \END '
k e
here
END
alias d='g( ' q=')'
d q
{ echo G; }
\g
