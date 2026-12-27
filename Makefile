# pumice Makefile. `make` or `make help` lists the targets.

SHELL := bash
.SHELLFLAGS := -euo pipefail -c
.DELETE_ON_ERROR:
.DEFAULT_GOAL := help
.SUFFIXES:
MAKEFLAGS += --warn-undefined-variables --no-builtin-rules --no-print-directory

# Every build and test runs at low CPU and IO priority, so the desktop stays usable while
# worktrees build. LOWPRIO=0 turns it off (benchmarks).
LOWPRIO ?= 1
ifeq ($(LOWPRIO),1)
$(shell renice -n 19 -p $$PPID >/dev/null 2>&1; ionice -c 3 -p $$PPID >/dev/null 2>&1)
endif
# Use the dev shell when not in it already. A flake.lock that does not match flake.nix is an error:
# without the flag nix writes a new one.
IN_NIX_SHELL ?=
ifeq ($(IN_NIX_SHELL),)
DEV ?= nix develop --no-update-lock-file -c
ifeq ($(shell command -v nix 2>/dev/null),)
$(error nix is not on PATH: install Nix, or run cargo build / cargo test directly)
endif
else
DEV ?=
endif

ARGS ?=
CARGO_TARGET_DIR ?=
NIX_FILES = git ls-files -z '*.nix'

.PHONY: help
help: ## Show this help
	@awk 'BEGIN {FS = ":.*?## "; printf "Usage: make <target> [VAR=value]\n"} \
	  /^##@/ {printf "\n\033[1m%s\033[0m\n", substr($$0, 5)} \
	  /^[a-zA-Z0-9_.-]+:.*?## / {printf "  \033[36m%-14s\033[0m %s\n", $$1, $$2}' $(MAKEFILE_LIST)

##@ Build
.PHONY: build run book book-live demos docs decisions clean release
build: ## Debug build of the workspace
	$(DEV) cargo build --workspace --locked

run: ## Run psh with ARGS, e.g. make run ARGS='-c "echo hi"'
	$(DEV) cargo run -q -p psh --locked -- $(ARGS)

book: ## Build the docs site (site/, pages in docs/book/src) to target/book
	nix build --no-update-lock-file -o target/book .#docs

# sync.mjs runs again when a page changes, and astro dev reloads the browser. A background job of
# sh ignores Ctrl-C, so the trap stops the watcher.
book-live: ## Serve the docs site at localhost:4321/pumice/, live as the pages change
	cd site && $(DEV) sh -c '[ -d node_modules ] || npm ci; node sync.mjs || exit; \
	  node --watch-path=../docs/book/src --watch-preserve-output sync.mjs & trap "kill $$! 2>/dev/null" EXIT; npx astro dev'

# The tapes run an optimized build (target/demo), so the timings they show are real. test-hooks, which lets
# it read a policy from a scratch folder, needs debug assertions, so the profile keeps them. The restricted
# tapes name the programs of NixOS (/run/current-system/sw/bin). vhs needs a monospace font that fontconfig
# finds, so the font comes from nixpkgs.
TAPES ?= $(wildcard docs/demo/features/[!_]*.tape)
demos: ## Record the gifs of docs/demo/features (TAPES='docs/demo/features/x.tape' for some)
	$(DEV) cargo build -p psh --features data,test-hooks --locked --profile demo \
	  --config 'profile.demo.inherits="release"' --config 'profile.demo.debug-assertions=true'
	fonts=$$(nix build --no-link --print-out-paths nixpkgs#jetbrains-mono) && \
	  printf '<?xml version="1.0"?>\n<fontconfig><dir>%s/share/fonts</dir><include ignore_missing="yes">/etc/fonts/fonts.conf</include></fontconfig>\n' \
	  "$$fonts" > target/demo-fonts.conf
	printf '%s\n' $(TAPES) | FONTCONFIG_FILE=$$PWD/target/demo-fonts.conf \
	  $(DEV) nix shell nixpkgs#vhs nixpkgs#yq-go nixpkgs#sqlite -c xargs -P6 -n1 vhs >/dev/null

docs: ## Write the book reference and the man page block from crates/psh/src/builtin/docs.rs
	PSH_DOCS_WRITE=1 $(DEV) cargo nextest run -p psh --features data --test docs --locked

decisions: ## Write spec/decisions/README.md, the index of the records
	tools/decisions-index > spec/decisions/README.md

clean: ## Remove build output
	rm -rf target result result-* dist

# Packages ship the static build with the data feature. Upload stays by hand. A fixed mtime and
# gzip -n make the tarballs reproducible, so the AUR sums match a rebuild of the same commit.
VERSION = $(shell sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n1)
# The own POSIX suite runs on the static binary of the host's architecture: CI tests only the glibc build.
release: ## Tarballs, deb, rpm and SHA256SUMS of the static builds in dist/
	rm -rf dist
	mkdir dist
	for a in x86_64:amd64 aarch64:arm64; do \
		arch=$${a%:*}; deb=$${a#*:}; \
		out=$$(nix build --no-update-lock-file --no-link --print-out-paths .#psh-static-$$arch-full); \
		if [ $$arch = $$(uname -m) ]; then PSH_POSIX_SUITES=own $(MAKE) posix PSH=$$out/bin/psh || exit 1; fi; \
		top=pumice-$(VERSION)-$$arch; \
		mkdir -p dist/tmp/$$top; \
		cp $$out/bin/psh $$out/share/man/man1/psh.1.gz LICENSE-MIT LICENSE-APACHE README.md dist/tmp/$$top/; \
		cp -r examples dist/tmp/$$top/; \
		tar -C dist/tmp --owner=0 --group=0 --numeric-owner --sort=name --mtime=@1 -cf - $$top \
			| gzip -9n > dist/$$top-linux-musl.tar.gz; \
		for fmt in deb rpm; do \
			ARCH=$$deb VERSION=$(VERSION) BIN=$$out $(DEV) nfpm package -f packaging/nfpm.yaml -p $$fmt -t dist/; \
		done; \
	done
	rm -rf dist/tmp
	cd dist && sha256sum -- * > SHA256SUMS && cat SHA256SUMS

##@ Aggregate
# check runs quick first: it fails fast, before any compile. The parallel step is output-synced so
# each target prints whole. clippy-data runs alone: beside the tests, its compile makes them reach
# their time limits.
.PHONY: quick check fix
quick: fmt-check comments typos lint-nix lint-actions decisions-check ## No-compile checks: format, comments, spelling, Nix, workflows, record index

check: ## Merge gate: quick, clippy test machete deny in parallel, clippy-data, mutants
	$(MAKE) quick
	$(MAKE) -j4 --output-sync=target clippy test machete deny
	$(MAKE) clippy-data
	$(MAKE) mutants

fix: ## Apply every automatic fix: clippy, format, nix lints, spelling
	$(DEV) cargo clippy --workspace --all-targets --locked --fix --allow-dirty
	$(DEV) cargo fmt --all
	$(NIX_FILES) | xargs -0r $(DEV) nixfmt
	$(DEV) statix fix .
	$(DEV) deadnix --edit .
	$(DEV) typos --write-changes
	@echo "Review the changes with 'git diff' before you commit."

##@ Quality
.PHONY: lint lint-nix lint-actions fmt fmt-check clippy clippy-data test test-core test-data test-ubuntu deny machete typos comments decisions-check
lint: clippy clippy-data comments typos machete lint-nix lint-actions ## All linters

lint-nix: ## statix (anti-patterns) and deadnix (unused code)
	$(DEV) statix check .
	$(DEV) deadnix --fail .

lint-actions: ## actionlint (syntax) and zizmor (security) on the workflows
	$(DEV) actionlint
	$(DEV) zizmor --offline --quiet .github/workflows

fmt: ## Format Rust and Nix files
	$(DEV) cargo fmt --all
	$(NIX_FILES) | xargs -0r $(DEV) nixfmt

fmt-check: ## Fail if a Rust or Nix file needs formatting
	$(DEV) cargo fmt --all --check
	$(NIX_FILES) | xargs -0r $(DEV) nixfmt --check

clippy: ## Clippy with warnings as errors
	$(DEV) cargo clippy --workspace --all-targets --locked --features psh/test-hooks -- -D warnings

clippy-data: ## Clippy of the build with the data feature
	$(DEV) cargo clippy --workspace --all-targets --locked --features psh/data -- -D warnings

# One after the other: a compile beside the tests makes them reach their time limits.
test: ## Tests (cargo nextest): test-core, then test-data
	$(MAKE) test-core
	$(MAKE) test-data

PARTITION ?= 1/1
test-core: ## Tests without the data feature; PARTITION=1/2 for the first half
	$(DEV) cargo nextest run --workspace --locked --features psh/test-hooks --no-tests=pass --partition slice:$(PARTITION)

test-data: ## Tests of the build with the data feature
	$(DEV) cargo nextest run -p psh --features data,test-hooks --bin psh --test data --test docs --locked

# It finds before a pull request what only a runner shows. The jail and the cap are those of `make mutants`.
UBUNTU ?= load plain jail
test-ubuntu: ## Tests as on a CI runner (docker): Ubuntu, 4 cores, no terminal; UBUNTU='load plain jail' picks some
	MUTANTS_RUNNER='$(MUTANTS_RUNNER)' MUTANTS_CAP='$(MUTANTS_CAP)' $(DEV) tests/ubuntu.sh $(UBUNTU)

deny: ## Licenses and advisories
	$(DEV) cargo deny check

machete: ## Unused dependencies
	$(DEV) cargo machete

decisions-check: ## The record index is current (make decisions writes it)
	@tools/decisions-index | diff -u spec/decisions/README.md - || { echo 'stale: run make decisions'; exit 1; }

typos: ## Spelling
	$(DEV) typos

COMMENT_FILES = '*.rs' '*.toml' '*.nix' '*.sh' Makefile
COMMENT_START = (//|^[[:space:]]*\#([[:space:]]|$$))
COMMENT_WORDS = decision [0-9]|psh-[a-z0-9]{3}|brief|taken from|copied from|ported from|for now|previously|no longer|temporary|temporarily|TODO|FIXME|XXX|HACK
# git grep exits 1 for no match. More is an error of its own, such as a bad pattern, and fails too.
comments: ## Comments say why: no history, origin, process words or decision numbers
	@git grep -nIiE '$(COMMENT_START).*($(COMMENT_WORDS))' -- $(COMMENT_FILES) && exit 1 || [ $$? = 1 ]
	@git grep -nIE '$(COMMENT_START).*(\b00[0-9][0-9]\b|spec/decisions)' -- $(COMMENT_FILES) && exit 1 || [ $$? = 1 ]
	@git grep -nIE '^[[:space:]]*//[^/!].*[;{}][[:space:]]*$$' -- '*.rs' && exit 1 || [ $$? = 1 ]

##@ Mutation tests
.PHONY: mutants mutants-all no-jail
BASE ?= origin/main
MUTANTS_DIR = target/mutants-diff
# Parallel mutants. Hosts with more cores pass a higher number.
MUTANTS_JOBS ?= 3
# One part of the mutants, for CI: 0/6 is the first of six.
MUTANTS_SHARD ?= 0/1
# A mutant of a process ID can make psh signal pid -1, that is every process of the user. Each test
# then runs in its own PID namespace, where such a signal ends only that test (tests/mutants-jail.sh). A
# host that can not make one runs no mutants: on a CI runner the signal would end the runner too.
MUTANTS_RUNNER := $(shell unshare --user --map-current-user --pid --fork --mount-proc true 2>/dev/null \
	&& echo unshare --user --map-current-user --pid --fork --mount-proc $(CURDIR)/tests/mutants-jail.sh)
# A compile server that the first build starts under the memory limit can not start the compiler.
SCCACHE_FIRST = command -v sccache >/dev/null && { sccache --start-server >/dev/null 2>&1 || :; };
# A mutant of a fork loop starts processes until it is killed, in each test that forks. The kernel counts the tasks of a
# user namespace apart from the rest of the host: MUTANTS_TASKS holds for all of a run, with no service manager. A test
# sets a limit of 9999, which can not be above this one.
MUTANTS_TASKS ?= 10000
MUTANTS_CAP := $(shell unshare --user --map-current-user prlimit --nproc=$(MUTANTS_TASKS) true 2>/dev/null \
	&& echo unshare --user --map-current-user prlimit --nproc=$(MUTANTS_TASKS))
MUTANTS_CAP_NOTE = $(if $(MUTANTS_CAP),:,echo 'mutants: no cap of tasks: prlimit or the user namespace is missing' >&2)
ifneq ($(MUTANTS_RUNNER),)
mutants mutants-all: export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER = $(MUTANTS_RUNNER)
else
mutants mutants-all: no-jail
no-jail: ; @echo 'mutants: no PID namespace on this host; run them in CI or on a host with unshare' >&2; exit 1
endif
# The check fails on a missed mutant and on a timeout (a test with no deadline hangs). The two lists
# print apart, so that a hang is not read as a miss.
mutants_report = for kind in missed timeout; do \
	if [ -s $(1)/mutants.out/$$kind.txt ]; then echo "mutants $$kind:"; cat $(1)/mutants.out/$$kind.txt; fi; done

mutants: ## Mutants of the diff against BASE (zero missed, zero timeout)
	@$(MUTANTS_CAP_NOTE)
	mkdir -p $(MUTANTS_DIR)
	rm -rf $(MUTANTS_DIR)/mutants.out
	git diff $(BASE) -- '*.rs' > $(MUTANTS_DIR)/changes.diff
	if [ -s $(MUTANTS_DIR)/changes.diff ]; then \
		status=0; \
		$(DEV) sh -c '$(SCCACHE_FIRST) ulimit -v 2000000; exec $(MUTANTS_CAP) env -u CARGO_TARGET_DIR MALLOC_ARENA_MAX=2 cargo mutants -j $(MUTANTS_JOBS) --shard $(MUTANTS_SHARD) --in-diff $(MUTANTS_DIR)/changes.diff --output $(MUTANTS_DIR)' || status=$$?; \
		$(call mutants_report,$(MUTANTS_DIR)); exit $$status; \
	else echo "mutants: no Rust changes since $(BASE)"; fi

mutants-all: ## Mutants of the whole workspace
	@$(MUTANTS_CAP_NOTE)
	mkdir -p target
	rm -rf target/mutants-all/mutants.out
	status=0; \
	$(DEV) sh -c '$(SCCACHE_FIRST) ulimit -v 2000000; exec $(MUTANTS_CAP) env -u CARGO_TARGET_DIR MALLOC_ARENA_MAX=2 cargo mutants -j $(MUTANTS_JOBS) --output target/mutants-all' || status=$$?; \
	$(call mutants_report,target/mutants-all); exit $$status

##@ Nix and POSIX suites
.PHONY: flake-check static posix posix-record l2 l3 compat prune
flake-check: ## nix flake check
	nix flake check --no-update-lock-file

static: ## Static musl builds for x86_64 and aarch64
	nix build --no-update-lock-file .#psh-static-x86_64 .#psh-static-aarch64 --no-link

PSH ?= $(or $(CARGO_TARGET_DIR),target)/debug/psh
posix: ## POSIX suites against PSH
	$(DEV) dash tests/posix/run.sh $(PSH)

posix-record: ## Record own expected output from dash, and L3 from zsh
	$(DEV) dash tests/posix/record.sh

l2: ## L2 suite (Oils, bash): a pass rate per slice; PSH_POSIX_PASSLIST=file writes the passing cases
	PSH_POSIX_SUITES=l2 $(MAKE) posix

l3: ## L3 suite (own zsh cases)
	PSH_POSIX_SUITES=l3 $(MAKE) posix

compat: ## Compat corpus (nvm, sdkman, conda, asdf; expected output from bash)
	PSH_POSIX_SUITES=compat $(MAKE) posix

##@ Benchmarks
.PHONY: bench bench-check
# Release build and benchmarks at full priority.
# The bench dev shell adds fish, zoxide, fzf and the zsh plugins of bench/configs.
BENCH_DEV ?= nix develop --no-update-lock-file .\#bench -c
bench: ## Measure the budgets of 0017 against dash, bash, zsh and fish (LOWPRIO=0 for exact numbers)
	$(BENCH_DEV) cargo build --release -p psh --locked
	$(BENCH_DEV) bench/bench.sh run

bench-check: ## Fail on more than 20% regression, or psh slower than zsh (run make bench first)
	$(BENCH_DEV) bench/bench.sh check

##@ Housekeeping
# git branch -d refuses a branch that another worktree has checked out, so it is safe to try all.
.PHONY: prune
prune: ## Prune worktrees; delete local branches merged into main
	git worktree prune
	current=$$(git branch --show-current); \
	for b in $$(git branch --merged main --format='%(refname:short)'); do \
		if [ "$$b" != main ] && [ "$$b" != "$$current" ]; then \
			echo "delete $$b"; git branch -d "$$b" || true; \
		fi; \
	done
