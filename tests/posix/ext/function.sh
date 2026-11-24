function f { echo "f $1"; }; f 1
function g () { echo g; }; g; function h (echo sub); h; function h2 ( ) ( echo sub2 ); h2
function a-b.c { echo a-b.c; }; a-b.c; function 1x() { echo 1x; }; 1x
function i
{ echo i; }
i
function l for x in 1 2; do echo $x; done; l
function r { echo out; echo err >&2; } 2>/dev/null; r
function if { echo if; }; 'if'
echo function; x=function; echo $x
function outer { function inner { echo inner; }; }; outer; inner
a-b() { echo "a-b $1"; }; a-b x; f.g () ( echo f.g ); f.g; 2x() { echo 2x; }; 2x; a::b() { echo a::b; }; a::b
