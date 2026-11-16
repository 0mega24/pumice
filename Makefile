.PHONY: build run test lint fmt fmt-check check check-steps clean clippy comments deny machete typos mutants mutants-all flake-check static posix posix-record

# Every build and test runs at low CPU and IO priority, so the desktop stays usable while
# worktrees build. LOWPRIO=0 turns it off (benchmarks).
LOWPRIO ?= 1
ifeq ($(LOWPRIO),1)
$(shell renice -n 19 -p $$PPID >/dev/null 2>&1; ionice -c 3 -p $$PPID >/dev/null 2>&1)
endif
# Use the dev shell when not in it already.
ifeq ($(IN_NIX_SHELL),)
DEV ?= nix develop -c
endif

CHECK_STEPS = fmt-check comments clippy test machete typos deny mutants
check:
	$(DEV) $(MAKE) --no-print-directory check-steps

check-steps:
	@for step in $(CHECK_STEPS); do \
		start=$$(date +%s); \
		$(MAKE) --no-print-directory $$step || exit 1; \
		echo "== $$step $$(( $$(date +%s) - start )) s"; \
	done

build:
	$(DEV) cargo build --workspace --locked

run:
	$(DEV) cargo run -q -p psh --locked -- $(ARGS)

lint: clippy comments typos machete

clean:
	rm -rf target result result-*

fmt:
	$(DEV) cargo fmt --all

fmt-check:
	$(DEV) cargo fmt --all --check

clippy:
	$(DEV) cargo clippy --workspace --all-targets --locked -- -D warnings

test:
	$(DEV) cargo nextest run --workspace --locked --no-tests=pass

deny:
	$(DEV) cargo deny check

machete:
	$(DEV) cargo machete

typos:
	$(DEV) typos

COMMENT_FILES = '*.rs' '*.toml' '*.nix' '*.sh' Makefile
COMMENT_START = (//|^[[:space:]]*\#([[:space:]]|$$))
COMMENT_WORDS = decision [0-9]|psh-[a-z0-9]{3}|brief|taken from|copied from|ported from|for now|previously|no longer|temporary|temporarily|TODO|FIXME|XXX|HACK
comments:
	@! git grep -nIiE '$(COMMENT_START).*($(COMMENT_WORDS))' -- $(COMMENT_FILES)
	@! git grep -nIE '^[[:space:]]*//[^/!].*[;{}][[:space:]]*$$' -- '*.rs'

BASE ?= origin/main
MUTANTS_DIR = target/mutants-diff
mutants:
	mkdir -p $(MUTANTS_DIR)
	git diff $(BASE) -- '*.rs' > $(MUTANTS_DIR)/changes.diff
	if [ -s $(MUTANTS_DIR)/changes.diff ]; then \
		$(DEV) sh -c 'ulimit -v 2000000; exec env -u CARGO_TARGET_DIR cargo mutants -j 3 --in-diff $(MUTANTS_DIR)/changes.diff --output $(MUTANTS_DIR)'; \
	else echo "mutants: no Rust changes since $(BASE)"; fi

mutants-all:
	$(DEV) sh -c 'ulimit -v 2000000; exec env -u CARGO_TARGET_DIR cargo mutants -j 3 --output target/mutants-all'

flake-check:
	nix flake check

static:
	nix build .#psh-static-x86_64 .#psh-static-aarch64 --no-link

PSH ?= $(or $(CARGO_TARGET_DIR),target)/debug/psh
posix:
	$(DEV) dash tests/posix/run.sh $(PSH)

posix-record:
	$(DEV) dash tests/posix/record.sh
