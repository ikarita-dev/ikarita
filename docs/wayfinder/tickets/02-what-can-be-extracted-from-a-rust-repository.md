---
type: Ticket
title: "What can be extracted from a Rust repository?"
description: "Which exact facts about architecture can tools extract from a Rust repository with no manual setup?"
x-wayfinder-type: research
x-wayfinder-status: resolved
x-wayfinder-blocked-by: []
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-11T15:46:23+09:00" }
verified: { by: "human:adusingi", at: "2026-12-13T10:29:16+09:00" }
---

## Question

Which exact facts about architecture can tools extract from a Rust repository with no manual setup?

Cover at least `cargo metadata`, `cargo-modules`, `cargo-depgraph`, rustdoc JSON output, rust-analyzer (and SCIP/LSIF indexes), `syn`, and tree-sitter. For each one establish:

- Which facts it gives: workspace members, crates, modules, dependencies between them, public items, doc comments, call relations.
- Whether it needs a full build, and how fast it is.
- Whether its output format is stable.
- Whether it can find entry points: HTTP routes (Axum), CLI commands (clap), MCP tools, Cloudflare Worker handlers and bindings.

End with a list of facts that are cheap and exact, facts that are possible but costly, and facts that cannot be extracted.

## Answer

Resolved 2026-12-11. Full findings with sources: branch `research/rust-extraction`,
file `docs/research/rust-extraction.md` (commit `ba17b6b`). The branch is never merged.

**Cheap and exact** (no build):

- Workspace members, crates, targets and binary roots (`cargo metadata`). Typed
  JSON with a written compatibility promise. Measured: 0.05 s with `--no-deps`,
  0.11 s for a full resolve of 336 packages.
- The dependency graph between crates, reverse dependencies, and the crates
  changed between two commits (`cargo metadata`, `guppy`).
- Framework tags from dependency names in `Cargo.toml`.
- Cloudflare bindings (D1, R2, KV, queues, Durable Objects, services), crons
  and routes, from `wrangler.toml` or `wrangler.jsonc`.
- Doc comments as written, and the module tree from `mod` declarations, by a
  parse with `syn` (`cfg` gates are not checked).
- Entry points that use attributes or macros, by a match on the syntax tree:
  Worker `#[event(fetch)]`, `#[tauri::command]`, rmcp `#[tool]`, clap derive,
  Askama `#[template(path)]`, and literal Axum `.route()` chains.

**Possible but costly** (needs a type-check; formats are not stable):

- The resolved module tree, `use` relations between modules, items, visibility
  and trait implementations. Two sources: the rust-analyzer `ra_ap_*` crates
  (stable toolchain, but an API that is explicitly unstable, released weekly),
  or rustdoc JSON (nightly, or `RUSTC_BOOTSTRAP=1`; the format changes often).
- Static call relations (rust-analyzer call hierarchy, or a SCIP index).
- Public API lists and their change between commits.

**Cannot be extracted without inference:**

- What a part does, beyond its doc comment.
- Targets of calls through `dyn` traits, generics, closures and function pointers.
- Routes built dynamically, and full nested route prefixes across functions.
- clap commands built with the builder API from non-literal values.
- Runtime links: HTTP calls between services, front-end calls to Tauri
  commands, SQL tables named in query strings.

**Facts later tickets depend on:**

- No tool finds entry points. Each framework needs its own syntax pattern.
- rust-analyzer's SCIP output carries no trait-implementation relations.
- `cargo-depgraph` is GPL-3.0 with no release since 2023-12. `cargo-call-stack`
  works only on embedded binaries.

**Not verified:** `rust-analyzer scip` was not run locally; no fixed Rust
pattern for UTCP tool definitions was found.

## Related

- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
