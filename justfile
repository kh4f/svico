lint:
	cargo fmt --check
	cargo clippy -- -D warnings

build:
	cargo b --release