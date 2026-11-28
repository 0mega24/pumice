#!/bin/sh
# Runs one test binary as the child of PID 1 in the namespace that the Makefile makes. Each such
# namespace numbers its processes the same way, so parallel mutants would share the temporary files
# that tests and psh name after a process ID: each run gets its own temporary folder. This shell stays
# PID 1, so the test gets signals as usual, and the kernel kills what is left when the shell ends.
dir=$(mktemp -d "${TMPDIR:-/tmp}/psh-jail.XXXXXX") || exit 1
TMPDIR=$dir "$@"
status=$?
rm -rf "${dir:?}"
exit "$status"
