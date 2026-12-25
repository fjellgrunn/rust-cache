[![Fjell Cache · Rust. Fresh reads and invalidation.](https://raw.githubusercontent.com/fjellgrunn/.github/852d51c72c2be6148576036a765d66b113c54f45/art/rust-cache.jpg)](https://getfjell.com/cache.html?language=rust)

[Field guide](https://getfjell.com/cache.html?language=rust) · [Diagram](https://getfjell.com/diagrams.html?language=rust#flow-cache) · [Connections](https://getfjell.com/architecture.html?language=rust#part-cache) · [Playbook](https://github.com/fjellgrunn/rust-cache/blob/9492e15725e1e73d728e43e8f84a36f7ad71031f/docs/playbooks.md) · [For agents](https://getfjell.com/agents.html)

# Fjell cache for Rust

> Reuse reads within a single scope. Test an initial miss, a hit, a failed read and a clean retry. Clear the session before changing readers.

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
