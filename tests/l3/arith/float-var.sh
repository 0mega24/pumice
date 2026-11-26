# A variable with float text is a float, and a float result is stored as it prints (0039).
x=1.5; echo $((x)) $((x+1)) $((x++)) $((x)) $((++x)) $((x--)) $((--x)) $((x))
x=3.; echo $((x/2)); x=-1.5; echo $((x)) $((-x)); x=" 1.5 "; echo $((x)); x=+1.5; echo $((x))
x="1.5+1"; echo $((x*2)); x=010.5; echo $((x)); x=1e3; echo $((x))
x=hello; echo $((x+1.5)); unset u; echo $((u+1.5)); e=; echo $((e+1.5))
x=1; echo $((x+=1.5)) $((x-=.5)) $((x*=1.5)) $((x/=2.)) $((x%=2))
x=7.5; echo $((x<<=1)); x=7.5; echo $((x&=3)); x=7.5; echo $((x|=8)); x=7.5; echo $((x^=1)); x=7.5; echo $((x>>=1))
x=2.5; echo $((x**=2)); x=2.5; echo $((x/=0)); x=2; echo $((x/=0.))
echo $((x=1./3)); echo $((y=2.5, y+1))
x=$((1/0.)); echo $x $((x+1)) $((-x)) $((x>1e308))
x=$((0./0)); echo $x $((x+1)) $((x==x))
x=$((-1/0.)); echo $x $((x))
# zsh writes a variable that arithmetic made with 10 decimals; the value is the same.
(( z = 1.5 )); echo $((z*2))
typeset -i n; n=1.9; echo $n; n=-1.9; echo $n; (( n = 2.7 )); echo $n
typeset -i m=5; (( m += 0.9 )); echo $m
