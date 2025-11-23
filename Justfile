default: test

test:
  cargo test

lint-check:
  cargo fmt --all -- --check
  cargo clippy --all-targets --all-features -- -D warnings

