# XCU 2.9.2: a pipeline of three commands with a group in the middle.
echo abc | { tr a-c A-C; } | tr -d B
