.PHONY: help check test deny fmt stealth fuzz

help: ## Show this help
	@grep -E '^[a-zA-Z_-]+:.*?## ' $(MAKEFILE_LIST) | \
		awk 'BEGIN {FS = ":.*?## "}; {printf "  %-12s %s\n", $$1, $$2}'

fmt: ## rustfmt check
	cargo fmt --check

fuzz: ## libFuzzer on the System One reply, 10 seconds, nightly
	PATH="$$(dirname $$(rustup which --toolchain nightly rustc)):$$PATH" \
		RUSTUP_TOOLCHAIN=nightly \
		cargo fuzz run wire_response -- -max_total_time=10
	cargo deny --manifest-path fuzz/Cargo.toml check
	bash scripts/forbid-deps.sh fuzz/Cargo.toml

test: ## cargo test --locked, including http and cli
	RUSTFLAGS="-D warnings" cargo test --locked
	RUSTFLAGS="-D warnings" cargo test --locked --features http
	RUSTFLAGS="-D warnings" cargo test --locked --features cli
	RUSTFLAGS="-D warnings" cargo test --locked --features http,cli

deny: ## cargo deny plus forbidden crates
	cargo deny check
	bash scripts/forbid-deps.sh
	cargo deny --manifest-path fuzz/Cargo.toml check
	bash scripts/forbid-deps.sh fuzz/Cargo.toml

stealth: ## empty homepage and FUNDING; keep description, topics, and keywords
	bash scripts/assert-stealth.sh snapif/snapif

workflows: ## actionlint and zizmor, same bar as CI
	actionlint
	zizmor --min-severity=high .github/workflows

check: ## fmt, stealth, clippy, rustdoc, test, deny, script tests, workflow lint
	cargo fmt --check
	$(MAKE) stealth
	RUSTFLAGS="-D warnings" cargo clippy --locked --all-targets -- -D warnings
	RUSTFLAGS="-D warnings" cargo clippy --locked --all-targets --features http -- -D warnings
	RUSTFLAGS="-D warnings" cargo clippy --locked --all-targets --features cli -- -D warnings
	RUSTFLAGS="-D warnings" cargo clippy --locked --all-targets --features http,cli -- -D warnings
	RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps
	RUSTFLAGS="-D warnings" cargo test --locked
	RUSTFLAGS="-D warnings" cargo test --locked --features http
	RUSTFLAGS="-D warnings" cargo test --locked --features cli
	RUSTFLAGS="-D warnings" cargo test --locked --features http,cli
	cargo deny check
	bash scripts/forbid-deps.sh
	cargo deny --manifest-path fuzz/Cargo.toml check
	bash scripts/forbid-deps.sh fuzz/Cargo.toml
	python3 scripts/test_workflow_triggers.py
	python3 scripts/test_forbid_deps.py
	python3 scripts/test_release_please_after_merge.py
	python3 scripts/test_install_dist_extract.py
	$(MAKE) workflows
