# Fjell cache for Rust

**Source preview · Rust 1.89+ · Apache-2.0**

A scoped read-through cache with bounded capacity, expiry and write invalidation.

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
- Related Fjell dependencies in this language — [types](https://github.com/fjellgrunn/rust-types) · [core](https://github.com/fjellgrunn/rust-core)
- The [component guide](https://getfjell.com/cache.html) compares roles across languages. The [Rust integration repository](https://github.com/fjellgrunn/rust) assembles the components.
- Use the checkout with Git available. Source dependencies, when present, use reviewed Git revisions. This preview has no package-registry release.

[Agent instructions](AGENTS.md) · [Playbooks](docs/playbooks.md) · [Implementation status](https://getfjell.com/languages.html#row-cache)
