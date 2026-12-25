# Using fjell-cache 0.1.0-alpha.1 with an agent

Repeated reads can share work only when they represent the same authorized view. Define the cache's lifetime and owner first.

**Read first.** Open [FJELL_AGENT.json](FJELL_AGENT.json) beside this file. Check `distribution` against the application before selecting `Cache`. This source preview uses pinned Git revisions. Check the exact commit before relying on an API or feature.

Wrap one reader with a Duration and bounded capacity. Import the matching Reader trait. Check invalidation on uncertain writes and ensure the cache instance cannot outlive the grant it serves.

**Skip it when appropriate.** A single read or a value that must always reflect the latest committed state can go directly to the authority.

**First test.** Warm the cache as A, start another read, then remove access before it returns and request the same address as B. The old value must not appear. Also force a failed load followed by a clean retry.

Choose the [API references](agent/api.md), [integration guide](agent/use.md), [verification steps](agent/verify.md) or [task instructions](agent/SKILL.md). Use the source instructions only in a matching checkout. This guidance grants no access or permission to change a service.

---

## Working in the source repository

The following project notes apply to the source checkout. Some commands and links refer to tests or tools omitted from installed packages. Check the cited revision before comparing results.

# Fjell cache for Rust

Work in `src/lib.rs` and its tests. Keep changes within this component. Use full typed keys and maintain explicit invalidation, without background timers.

Read [the playbooks](docs/playbooks.md) and the public API in [README.md](README.md).
Use Rust 1.89+. Keep direct Fjell dependencies pinned to reviewed commits. Do not
introduce a dependency on the integration package or reach into a sibling working tree.
Exercise failure paths with synthetic data in a disposable environment. Keep credentials
and real customer data out of code, fixtures, logs and test output.

Add a failing regression for the smallest relevant input, implement the fix and run
the commands below. Report revisions, enabled features, backend versions, skipped
checks and residual risks. Publishing and deployments are separate tasks.

```sh
cargo fmt --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo test --locked --all-features
cargo package --locked --list
```
