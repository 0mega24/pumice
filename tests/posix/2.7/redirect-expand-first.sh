# XCU 2.7: the targets are all expanded before the first one is opened.
: >f >$(test -e f && echo y >h; echo g)
test -e h && echo opened-first || echo expanded-first
{ :; } >f2 >$(test -e f2 && echo y >h2; echo g2)
test -e h2 && echo opened-first || echo expanded-first
/bin/echo x >f3 >$(test -e f3 && echo y >h3; echo g3)
test -e h3 && echo opened-first || echo expanded-first
