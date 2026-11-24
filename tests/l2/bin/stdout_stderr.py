#!/bin/sh
# The Oils spec/bin/stdout_stderr.py without Python: writes to both streams, and exits with a status.
echo "${1-STDOUT}"
echo "${2-STDERR}" >&2
exit "${3-0}"
