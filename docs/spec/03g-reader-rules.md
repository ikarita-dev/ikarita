---
type: Spec
title: "ikarita v0 spec — the rules of a reader"
description: "Specifies the rules that each reader of ikarita obeys: no configuration, no build and no network, facts only, the same facts for the same code, and the licence of a reader and of its libraries."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-17T13:04:54+09:00" }
---

This file specifies the rules that each reader obeys, in v0 and after.
What a reader receives and gives back is in
[The reader boundary](/spec/03a-reader-boundary.md). The outside commands
that a reader can run are in
[The command runner](/spec/03e-command-runner.md).

# The rules

1. **No configuration.** A reader reads no configuration file of ikarita,
   and needs no setting from the person (D18, D57).
2. **No build, no network.** A reader never builds the code and never uses
   the network (D59). It runs only the commands of
   [The command runner](/spec/03e-command-runner.md).
3. **Facts only.** A reader never draws, never writes a file, never reads
   git, and never decides how the map looks (D76). It never changes a file
   of the tree.
4. **The same code gives the same facts.** No fact depends on the time, on
   the computer, on the system, on the user, on an environment variable of
   the person, on the order of the file system, on a hash order or on a
   random number (D69, D72). A reader reads the files in the order of the
   list, and gives each list in the order that the model gives.
5. **The licence.** A contributor gives a reader under the licence of
   ikarita, `MIT OR Apache-2.0` (D63, D65). A library that a reader uses
   must have a licence that allows this. The allowed licences are exactly
   those of `deny.toml` ([The libraries](/spec/16d-libraries.md)):
   `MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Zlib`,
   `Unicode-3.0` and `Unicode-DFS-2016`. The libraries that the readers
   of v0 use to parse:

| Library | Reader | Parses | Licence |
| --- | --- | --- | --- |
| `syn`, `proc-macro2` | `rust` | Rust files | `MIT OR Apache-2.0` |
| `toml_edit` | `rust`, `wrangler` | `Cargo.toml`, `wrangler.toml`, with the line of each key | `MIT OR Apache-2.0` |
| `tree-sitter`, `tree-sitter-go` | `go` | Go files | MIT |
| `tree-sitter`, `tree-sitter-typescript`, `tree-sitter-javascript` | `js` (from `0.1.0-alpha.5`) | TypeScript, TSX and JavaScript files | MIT |

The Wrangler reader parses `wrangler.json` and `wrangler.jsonc` with a
parser of its own, with the line of each key (see
[The Wrangler reader](/spec/06a-wrangler-reader.md), "The parse").

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D18, D57 | The rules (no configuration) |
| D59 | The rules (no build, no network) |
| D63, D65 | The rules (the licence) |
| D69, D72 | The rules (the same code gives the same facts) |
| D76 | The rules (facts only) |

# Related

- [The reader boundary](/spec/03a-reader-boundary.md)
- [The command runner](/spec/03e-command-runner.md)
- [The libraries](/spec/16d-libraries.md)
