.PHONY: setup dev test fmt lint check build run docker clean

setup:
	cp -n .env.example .env || true
	cargo fetch

dev:
	cargo run

test:
	cargo test

fmt:
	cargo fmt --all

lint:
	cargo clippy --all-targets --all-features -- -D warnings

check:
	cargo fmt --all -- --check
	cargo clippy --all-targets --all-features -- -D warnings
	cargo test

build:
	cargo build --release

run:
	./target/release/axum-rust-monolithic-boilerplate

docker:
	docker compose up --build

clean:
	cargo clean
