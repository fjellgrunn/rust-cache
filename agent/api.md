# Source map · fjell-cache 0.1.0-alpha.1

Check `fjell-cache` in Cargo.lock. The default crate name in source is `fjell_cache`. Check for a local dependency rename in Cargo.toml.

## Start here

- [`Cache`](https://github.com/fjellgrunn/rust-cache/blob/9492e15725e1e73d728e43e8f84a36f7ad71031f/src/lib.rs#L10) · declaration

Wrap one reader with a Duration and bounded capacity. Import the matching Reader trait. Check invalidation on uncertain writes and ensure the cache instance cannot outlive the grant it serves.

Use these anchors to inspect the declarations and the relevant examples in a single revision. A file path is a reference for reading source. It does not grant a supported deep import. Confirm argument and return types before editing the caller.

## Read a check before implementing

- [`lru_and_expiry`](https://github.com/fjellgrunn/rust-cache/blob/9492e15725e1e73d728e43e8f84a36f7ad71031f/tests/contract.rs#L41)
- [`invalidate_on_uncertain_writes`](https://github.com/fjellgrunn/rust-cache/blob/9492e15725e1e73d728e43e8f84a36f7ad71031f/tests/contract.rs#L62)
- [`wrong_key`](https://github.com/fjellgrunn/rust-cache/blob/9492e15725e1e73d728e43e8f84a36f7ad71031f/tests/contract.rs#L83)

The [reference file](https://github.com/fjellgrunn/rust-cache/blob/9492e15725e1e73d728e43e8f84a36f7ad71031f/tests/contract.rs) comes from `9492e15725e1e73d728e43e8f84a36f7ad71031f`. Its SHA-256 is `2ffb92da82b2e348df8b3128549030ea20d2af48b343761a58a58e53005bb139`. Compare the complete file at that commit with the recorded bytes if there is a version discrepancy.

## Catch the wrong result

Warm the cache as A, start another read, then remove access before it returns and request the same address as B. The old value must not appear. Also force a failed load followed by a clean retry.

[Run the source checks](verify.md) · [Plan an integration](use.md)
