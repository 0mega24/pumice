# XCU 2.9.2: a pipeline stage that is a group sees end of file.
echo a | { cat; } | cat
