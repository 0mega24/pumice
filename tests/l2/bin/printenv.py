#!/bin/sh
# The Oils spec/bin/printenv.py without Python: prints each variable of the environment, or None.
exec awk 'BEGIN { for (i = 1; i < ARGC; i++) print (ARGV[i] in ENVIRON) ? ENVIRON[ARGV[i]] : "None" }' "$@"
