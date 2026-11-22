# XCU 2.13.1: a backslash that comes from an expansion is an escape in a pattern.
bs='\a\z' s='\' a='*'
case az in $bs) echo 1; esac
case '\a\z' in "$bs") echo 2; esac
case x in $s$a) echo no; esac
case '*' in $s$a) echo 3; esac
case '\' in $s$s) echo 4; esac
w='ab\bc'
echo ${w#*${s}b} ${w%${s}b*}
