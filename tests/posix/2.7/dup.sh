# XCU 2.7.6: >&2 duplicates descriptors.
{ echo err >&2; } 2>&1
