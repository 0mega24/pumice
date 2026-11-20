# XCU 2.14 eval: break, continue and return in the text act on the loop or function around eval.
for i in 1 2 3; do
    eval 'if [ $i = 2 ]; then continue; fi'
    eval 'if [ $i = 3 ]; then break; fi'
    echo "i=$i"
done
f() { eval 'return 5'; echo no; }
f
echo "f=$?"
