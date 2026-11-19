# XCU 2.9.4.3: a pattern after the match does not expand.
case a in a) echo hit ;; $(echo expanded >&2)) echo no ;; esac
