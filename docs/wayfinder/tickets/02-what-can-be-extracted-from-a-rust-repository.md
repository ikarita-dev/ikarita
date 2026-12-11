---
type: Ticket
title: "What can be extracted from a Rust repository?"
description: "Which exact facts about architecture can tools extract from a Rust repository with no manual setup?"
ticket_type: research
status: open
blocked_by: []
timestamp: 2026-12-11T15:35:42+09:00
---

## Question

Which exact facts about architecture can tools extract from a Rust repository with no manual setup?

Cover at least `cargo metadata`, `cargo-modules`, `cargo-depgraph`, rustdoc JSON output, rust-analyzer (and SCIP/LSIF indexes), `syn`, and tree-sitter. For each one establish:

- Which facts it gives: workspace members, crates, modules, dependencies between them, public items, doc comments, call relations.
- Whether it needs a full build, and how fast it is.
- Whether its output format is stable.
- Whether it can find entry points: HTTP routes (Axum), CLI commands (clap), MCP tools, Cloudflare Worker handlers and bindings.

End with a list of facts that are cheap and exact, facts that are possible but costly, and facts that cannot be extracted.

## Related

- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
