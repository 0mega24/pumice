#!/bin/sh
# The Oils spec/bin/read_from_fd.py without Python: prints the number and the text of each descriptor.
for fd; do
    printf '%s: ' "$fd"
    cat <&"$fd"
done
