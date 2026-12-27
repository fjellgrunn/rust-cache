# fjell-cache · Rust

Cache reads in a bounded scope with expiry. Keep the backing reader authoritative and invalidate cached entries when the underlying record changes.

[Source preview 0.1.0-alpha.1](https://github.com/fjellgrunn/rust-cache/tree/9492e15725e1e73d728e43e8f84a36f7ad71031f) · [Tests](tests) · [Integration checks](docs/playbooks.md)

## Reuse a read safely

Keep an instance within one authorization scope. Read the same complete key twice, update the record through the store and read it again. Invalidate stale entries after writes and separate the cache from the authoritative store.

**Public API** · `Cache`

## Install in an application

Use Rust 1.89 or later with Git. Add this line under `[dependencies]` in `Cargo.toml`.

```toml
fjell-cache = { git = "https://github.com/fjellgrunn/rust-cache", rev = "9492e15725e1e73d728e43e8f84a36f7ad71031f" }
```

[API reference](https://getfjell.com/cache.html?language=rust) · [Diagram](https://getfjell.com/diagrams.html?language=rust#flow-cache) · [Dependencies](https://getfjell.com/architecture.html?language=rust#part-cache)

## Implementation details

Keep an instance per principal and projection. A cache miss asks its backing reader
for the complete typed key. Hits update recency without extending the original lifetime.
A writable backing store can receive guarded mutations. The cache invalidates the key
even when a write reports an uncertain outcome. Independent writes, related summaries
and query results need explicit invalidation. A cache hit is never proof of persistence.

## Try this checkout

```sh
cargo test --locked --all-features
```

Use `Cache::new(reader, Duration::from_secs(30), 128)?`. The cache implements Store
when its source supports it. Call `invalidate(&key)` or `clear()`.

## Component boundary

- Cargo crate `fjell-cache` exposes `fjell_cache`. See the [implementation](src/lib.rs) and [contract tests](tests).
- Related libraries · [types](https://github.com/fjellgrunn/rust-types) · [core](https://github.com/fjellgrunn/rust-core)
- The [component guide](https://getfjell.com/cache.html) compares roles across languages. The [Rust integration repository](https://github.com/fjellgrunn/rust) assembles the components.
- Use the checkout with Git available. Source dependencies, when present, use reviewed Git revisions. This preview has no package-registry release.

[Agent instructions](AGENTS.md) · [Playbooks](docs/playbooks.md) · [Implementation status](https://getfjell.com/languages.html#row-cache)
