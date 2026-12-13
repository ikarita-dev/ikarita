---
type: Ticket
title: "What can be extracted from a Go repository?"
description: "Which exact facts about architecture can tools extract from a Go repository with no manual setup?"
x-wayfinder-type: research
x-wayfinder-status: resolved
x-wayfinder-blocked-by: []
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-11T15:46:07+09:00" }
verified: { by: "human:adusingi", at: "2026-12-13T10:29:16+09:00" }
---

## Question

Which exact facts about architecture can tools extract from a Go repository with no manual setup?

Cover at least `go list -json`, `golang.org/x/tools/go/packages`, the call-graph packages in `x/tools`, `gopls` (and SCIP indexes), `go doc`, and tree-sitter. For each one establish:

- Which facts it gives: modules, packages, imports between them, exported items, doc comments, call relations.
- Whether it needs a full build, and how fast it is.
- Whether its output format is stable.
- Whether it can find entry points: HTTP routes, CLI commands (cobra and the standard `flag` package), MCP tools.

End with the same three lists as the Rust ticket, so the two can be compared.

## Answer

Resolved 2026-12-11. Full findings with sources: branch `research/go-extraction`,
file `docs/research/go-extraction.md` (commit `6acaec8`). The branch is never merged.

**Cheap and exact** (the `go` command or a parse only):

- Modules, versions and replacements (`go list -m -json all`, `go mod graph`).
- Packages, folders, files, and direct and transitive imports (`go list -json`,
  `-deps`). Measured: 0.57 s for 358 packages.
- `main` packages and package doc comments.
- Declarations, exported items and item doc comments, from a parse
  (`go/parser` + `go/doc`, or tree-sitter). A parse needs no Go toolchain.

**Possible but costly** (needs a type-check of the code and its dependencies):

- Interface implementations and "who uses this item" (`go/types`, gopls, `scip-go`).
- Call graphs: `static` is exact for direct calls; CHA, RTA and VTA cover
  dynamic calls, and RTA and VTA need a whole program from `main`.
- Change of the exported API between two commits (`apidiff`).

**Cannot be extracted without inference:**

- HTTP routes (net/http, chi), the cobra command tree, `flag` definitions,
  Bubble Tea programs, MCP and UTCP tools. All need pattern matching on the
  syntax tree.
- Calls through `reflect` or `//go:linkname`, and code under other build tags.
- Grouping of packages into components.

**Facts later tickets depend on:**

- `go list` fails where there is no `go.mod`. For Go code in a subfolder beside
  Rust code, the tool must find the `go.mod` files first.
- `go list -json` prints a stream of JSON objects, not one array.
- A tool written in Rust can run `go list` as a subprocess, parse with the
  `tree-sitter-go` crate, and read a `scip-go` index with the `scip` crate.
- Without a Go toolchain, build tags, module resolution, and all type and
  call-graph facts are lost.

**Not verified:** the speed of `callgraph`, `scip-go` and the tree-sitter Go
grammar; a written stability promise for the `go list` JSON schema; how Go
servers define UTCP tools.

## Related

- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
