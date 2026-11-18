# XCU 2.7: several redirections of one descriptor restore the first state.
echo a >f; { echo b; } >g >h; echo c; cat g; cat h
