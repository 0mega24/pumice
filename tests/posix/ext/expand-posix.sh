# In posix mode each form is an error at run time (status 2), or has its POSIX meaning.
t() { (eval "$1"; echo not here); echo $?; }
v=abc x=v
set -o posix
echo {a,b} {1..3} x{,}y; for w in {a,b}; do echo $w; done
t 'echo ${v/b/x}'; t 'echo ${v:1}'; t 'echo ${v^}'; t 'echo ${v,,b}'; t 'echo ${!x}'; t 'echo ${@:1}'
t 'cat <<<x'; t 'cat <(echo x)'; t 'echo > >(cat)'; t 'function f { echo f; }'; t 'a-b() { echo f; }'; t 'if false; then cat <<<x <(:) ${v:1}; function f { :; }; fi; exit 3'
set +o posix
echo {a,b} ${v/b/x} ${!x}; cat <<<x <(echo y); function f { echo f; }; f
