# XCU 2.9.4.3: an unquoted expansion in a pattern is a pattern.
p="a*"
case abc in $p) echo glob ;; esac
case abc in "$p") echo lit ;; *) echo none ;; esac
