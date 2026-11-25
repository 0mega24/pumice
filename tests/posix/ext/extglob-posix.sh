# In posix mode the parser does not read an extended pattern, and the option has no effect (0036).
shopt -s extglob
touch a 'x(y)'
g='@(a)' v=aab p='+(a)'
echo $g
set -o posix
echo $g x*(y) "${v##$p}"
case a in $g) echo on;; *) echo off;; esac
eval 'case a in @(a)) echo on;; esac'
echo not reached
