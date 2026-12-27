#!/usr/bin/env bash
# Runs the test binaries as a CI lane does: Ubuntu 24.04, 4 cores, the environment of a GitHub runner, no terminal.
# usage: tests/ubuntu.sh [load] [plain] [jail]   from the root of the repo, in the dev shell; all three side by side
# plain: test-core and test-data, then the rows that start many shells REPEATS times more: one that expects one of two
# right orders fails only in some runs. jail: the same in the namespaces of the mutants (MUTANTS_RUNNER of the Makefile).
# load: rounds of test-core while busy loops take a part of the cores. A right row can be late once, so it fails for a test
# that fails in two rounds: that one needs a fast machine. One that failed once is in the output.
set -euo pipefail
image=ubuntu:24.04@sha256:541f4bc68ba6724c7bbf055e3f8e9fd1be134f690a5521a22e7904249ed82f09
work=$PWD/target/ubuntu

tests() { # name of the build, nextest flags
	# shellcheck disable=SC2086 # The cap is a command with its flags.
	$cap cargo-nextest nextest run --binaries-metadata "$work/$1.json" --cargo-metadata "$work/cargo.json" \
		--no-fail-fast --status-level fail --final-status-level fail "${@:2}"
}

if [ "${1-}" = in ]; then
	mode=$2
	if [ "$(id -u)" = 0 ]; then
		# A runner has this node, and a test needs one block device. Nothing can open it.
		mkdir -p /run/systemd/inaccessible "$XDG_CONFIG_HOME" "$XDG_RUNTIME_DIR" "$RUNNER_TEMP"
		mknod -m 000 /run/systemd/inaccessible/blk b 0 0
		chown -R "$OWNER" /home/runner "$XDG_RUNTIME_DIR"
		chmod 700 "$XDG_RUNTIME_DIR"
		exec setpriv --reuid "${OWNER%:*}" --regid "${OWNER#*:}" --clear-groups "$0" in "$mode"
	fi
	set +eu
	# shellcheck source=/dev/null
	source "$work/dev-env.sh"
	export HOME=/home/runner
	unset TERM
	status=0 cap=
	if [ "$mode" = jail ]; then
		cap=$MUTANTS_CAP
		export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER=$MUTANTS_RUNNER
	fi
	if [ "$mode" = load ]; then
		for ((i = 0; i < ${LOAD:-3}; i++)); do while :; do :; done & done
		for ((i = 0; i < ${ROUNDS:-3}; i++)); do
			tests core 2>~/round
			code=$?
			cat ~/round
			# 100: a test failed. Any other error is not one of the load.
			[ "$code" = 0 ] || [ "$code" = 100 ] || status=1
			awk '/^ +[A-Z]+ \[.*\(/ { print $(NF - 1), $NF }' ~/round | sort -u >>~/failed
		done
		again=$(sort ~/failed | uniq -d)
		[ -z "$again" ] || { echo "failed in more than one round: $again"; status=1; }
	else
		tests core || status=1
		tests data || status=1
	fi
	if [ "$mode" = plain ]; then
		tests core -E 'binary(cli) | binary(exec)' --stress-count "${REPEATS:-10}" || status=1
	fi
	exit "$status"
fi

command -v docker >/dev/null || { echo 'test-ubuntu: no docker on this host: run it on one that has it' >&2; exit 1; }
mkdir -p "$work"
nix print-dev-env --no-update-lock-file .#ci >"$work/dev-env.sh"
cargo metadata --locked --format-version 1 >"$work/cargo.json"
list() { # name of the build, flags. Its own folder, all in the repo: each build has its own psh at the path that its tests know.
	CARGO_BUILD_BUILD_DIR=$work/$1 cargo nextest list --locked --list-type binaries-only --message-format json \
		--target-dir "$work/$1" "${@:2}" >"$work/$1.json"
}
list core --workspace --features psh/test-hooks
list data -p psh --features data,test-hooks --bin psh --test data --test docs

[ $# -gt 0 ] || set -- load plain jail
cores=$(nproc) pids=()
# Ctrl-C does not reach a background job, and its container would run on.
trap 'docker rm -f "${@/#/psh-ubuntu-$$-}" >/dev/null 2>&1 || :' EXIT
for mode; do
	# Each gets the 4 cores of a runner, from the last ones down.
	cores=$((cores - 4))
	docker run --rm --init --name "psh-ubuntu-$$-$mode" --cpuset-cpus "$cores-$((cores + 3))" --security-opt seccomp=unconfined \
		--security-opt apparmor=unconfined --security-opt systempaths=unconfined \
		-v /nix:/nix:ro -v "$PWD:$PWD:ro" -w "$PWD" -e OWNER="$(id -u):$(id -g)" -e MUTANTS_RUNNER -e MUTANTS_CAP -e LOAD -e ROUNDS -e REPEATS \
		-e CI=true -e GITHUB_ACTIONS=true -e RUNNER_TEMP=/home/runner/work/_temp \
		-e XDG_CONFIG_HOME=/home/runner/.config -e XDG_RUNTIME_DIR=/run/user/1001 \
		"$image" "$PWD/tests/ubuntu.sh" in "$mode" </dev/null >"$work/$mode.log" 2>&1 &
	pids+=("$!")
done
status=0
for mode; do
	if wait "${pids[0]}"; then echo "ubuntu $mode: passed"; else
		status=1
		echo "ubuntu $mode: failed, $work/$mode.log:"
		cat "$work/$mode.log"
	fi
	grep -aE '^ +(Summary|[A-Z]+) \[' "$work/$mode.log" | sort -u || :
	pids=("${pids[@]:1}")
done
exit "$status"
