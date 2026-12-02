p() { printf '<%s>' "$@"; echo; }
# Lists: nested, with prefix and suffix, empty items, unmatched braces and quotes.
x=X HOME=/home/bob
p {a,b} -{a,={b,c}=,d}- {a,b}{c,d} x{,}y {,} {,}'' {{a,b}} {{a,b} {a,{b,c} {a,b}} }{a,b} {a,b}{
p {} {a} {a b,c} {a\,b} \{a,b} {a,b\} "{a,b}" {"a,b",c} {'a b',"c d"} {$x,y}${x}{,z} {~,x} ~{/a,/b}
p {a,b}$(echo {c,d}) {a,"$x $x"} {a,$((1 + 1))} {a,b,1..3}
i=0; p {a,b}-$((i += 1))
# Ranges: steps, padding, letters, and texts that are not a range.
p {1..5} {5..1} {1..9..2} {9..1..-4} {1..4..-1} {1..3..0} {01..10..3} {-01..2} {9..012} {-2..2} {+1..3} {1..1}
p {a..e} {e..a..2} {a..a} {Z..X} x{1..2}{a..b}y {a,_{1..2}_}
p {1..a} {1...3} {1..} {..3} {a..bc} {1..2..3..4} {1..2..x} {"1"..3} {a..1}
# Where it applies: command words, `for` words and items of an array literal.
for w in {a,b}{1..2}; do p "$w"; done
a=({x,y} [5]={x,y} {1..3}); p "${a[@]}"
v={a,b}; p "$v"; case {a,b} in '{a,b}') echo literal;; esac; p ${nope-{a,b\}}
{ec,x}ho hi 2>/dev/null; e{ch,}o hi
export {b1,b2}=3; p "$b1" "$b2"
p {9223372036854775806..9223372036854775807}
p {1..2..-9223372036854775808}
# The backslash in a letter range is an empty word.
printf '<%s>' {Z..a}; echo
