# XCU 2.7.5: <& duplicates an input descriptor.
echo data >f
cat 3<f <&3
