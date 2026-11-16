.PHONY: check comments fmt fmt-check clippy test deny machete typos mutants mutants-all flake-check static posix posix-record

CHECK_STEPS = fmt-check comments clippy test machete typos deny mutants
check:
	@for step in $(CHECK_STEPS); do \
		start=$$(date +%s); \
		$(MAKE) --no-print-directory $$step || exit 1; \
		echo "== $$step $$(( $$(date +%s) - start )) s"; \
	done

fmt:
	cargo fmt --all

fmt-check:
	cargo fmt --all --check

clippy:
	cargo clippy --workspace --all-targets --locked -- -D warnings

test:
	cargo nextest run --workspace --locked --no-tests=pass

deny:
	cargo deny check

machete:
	cargo machete

typos:
	typos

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
	ulimit -v 2000000; if [ -s $(MUTANTS_DIR)/changes.diff ]; then \
		env -u CARGO_TARGET_DIR cargo mutants -j 3 --in-diff $(MUTANTS_DIR)/changes.diff --output $(MUTANTS_DIR); \
	else echo "mutants: no Rust changes since $(BASE)"; fi

mutants-all:
	ulimit -v 2000000; env -u CARGO_TARGET_DIR cargo mutants -j 3 --output target/mutants-all

flake-check:
	nix flake check

static:
	nix build .#psh-static-x86_64 .#psh-static-aarch64 --no-link

PSH ?= $(or $(CARGO_TARGET_DIR),target)/debug/psh
posix:
	dash tests/posix/run.sh $(PSH)

posix-record:
	dash tests/posix/record.sh
