# Application cache in Rust · fjell-cache 0.1.0-alpha.1

Repeated reads can share work only when they represent the same authorized view. Define the cache's lifetime and owner first.

## Check the fit

A single read or a value that must always reflect the latest committed state can go directly to the authority.

A miss, an expired value and an outage have different meanings. Neither an outage nor an eviction proves that the record was deleted.

## Locate the implementation

Use Cargo.lock and cargo metadata to locate the selected crate source. Check the Git revision and active features, including transitive features. The expected entry in the distributed project is `AGENTS.md`. If an older artifact has no guide, compare the version and revision with the [reference checkout](https://github.com/fjellgrunn/rust-cache/tree/9492e15725e1e73d728e43e8f84a36f7ad71031f). Use the matching guide as an external reference.

This source preview uses pinned Git revisions. Check the exact commit before relying on an API or feature.

## Start with the public surface

`Cache`

Wrap one reader with a Duration and bounded capacity. Import the matching Reader trait. Check invalidation on uncertain writes and ensure the cache instance cannot outlive the grant it serves.

Find the relevant definitions in [the source map](api.md). Inspect [the source example or test](https://github.com/fjellgrunn/rust-cache/blob/9492e15725e1e73d728e43e8f84a36f7ad71031f/tests/contract.rs) for concrete argument shapes. Confirm imports with the package's own exports. Avoid paths inside an implementation just because an example can reach them from its source checkout.

## Ask for a bounded change

Wrap a counting reader. Use two reads of A/0, a write, invalidation and another read. Repeat the same local ID as a different principal.

Keep application policy separate from what a library demonstrates. With a valid cached value the second read avoids a load. After invalidation the returned amount reflects the update. Confirm the counterexample in [the verification guide](verify.md) before enabling the change.

## Give the agent a starting point

In a project-aware coding tool such as Claude Code, point to the exact installed directory. In ChatGPT, share the contract file, public declarations or cited test, and a small synthetic input. Omit customer data and credentials. Without a runner, ask for a test and label its result as predicted.

> Read the installed fjell-cache manifest and FJELL_AGENT.json or the attached copies. State the revision and one reason to skip this dependency. Wrap a counting reader. Use two reads of A/0, a write, invalidation and another read. Repeat the same local ID as a different principal. First propose a failing check. Warm the cache as A, start another read, then remove access before it returns and request the same address as B. The old value must not appear. Also force a failed load followed by a clean retry. Use only synthetic data. Ask before any external write or new service. Separate predictions from tests you actually ran. Show a timeline of reads, invalidations and source calls. Omit principal identifiers and raw cache keys from logs.

[Read the machine contract](../FJELL_AGENT.json) · [Open the workflow](SKILL.md)
