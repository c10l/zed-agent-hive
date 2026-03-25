.PHONY: all build dev check clippy fmt clean install-deps

all: fmt check clippy build

build:
	cargo build --release --target wasm32-wasip2

dev:
	cargo build --target wasm32-wasip2

check:
	cargo check

clippy:
	cargo clippy -- -D warnings

fmt:
	cargo fmt

clean:
	cargo clean

install-deps:
	rustup target add wasm32-wasip2
