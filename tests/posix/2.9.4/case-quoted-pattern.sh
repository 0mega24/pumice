# XCU 2.9.4.3: quoted pattern bytes are plain.
case "*" in "*") echo a ;; esac
case x in "*") echo b ;; *) echo c ;; esac
case "*" in \*) echo d ;; esac
case ab in 'a'*) echo e ;; esac
