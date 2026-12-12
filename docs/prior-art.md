---
type: Research
title: Prior art — tools that work on the same problem
description: Existing tools for seeing and documenting the architecture of a codebase. Written from the agent's memory on 2026-12-11 and not yet verified against primary sources.
status: deprecated
superseded_by: /wayfinder/tickets/01-what-do-existing-tools-already-do.md
tags: [ikarita, research, prior-art]
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-12T09:54:28+09:00" }
---

# Status

**Superseded.** The verified findings are in the answer of the ticket
[What do existing tools already do?](/wayfinder/tickets/01-what-do-existing-tools-already-do.md).
This file is kept as the starting list.

This list comes from the agent's memory. Names are reliable;
details such as current maintenance, licence and features may be out of date.
The ticket [What do existing tools already do?](/wayfinder/tickets/01-what-do-existing-tools-already-do.md)
checks each one before any decision uses it.

# Tools

| Tool | What it does | Relevance |
| --- | --- | --- |
| Structurizr | Architecture as code with the C4 model; renders diagrams from a DSL. | A model layer. |
| LikeC4 | Architecture as code, C4-like, with live diagrams. | A model layer with an interactive view. |
| DeepWiki (and `deepwiki-open`) | A language model writes a wiki with diagrams for a repository. | Close to questions 1 and 2 of the brief. |
| GitDiagram | Turns a repository into a diagram. | Quick overview. |
| CodeViz | Editor extension with interactive maps of a codebase. | Interactive view. |
| Swimm | Documents linked to code; warns when the code under a document changes. | Staleness detection. |
| PR Lens | Animated architecture and data-flow diagrams from one JSON document; "blast radius" of a change. | The owner's inspiration for the graphic view. |
| dependency-cruiser, madge | Module dependency graphs for JavaScript and TypeScript, with rules. | Extracted facts for TypeScript. |
| go-callvis | Call graph for Go. | Extracted facts for Go. |
| ArchUnit, ts-arch | Tests that fail when architecture rules are broken. | Enforcement instead of description. |
| Mermaid, D2, PlantUML | Diagram languages written as text. | Render layer. |

# Not yet examined

- Rust-specific extraction: `cargo metadata`, `cargo-modules`,
  `cargo-depgraph`, rustdoc JSON output, rust-analyzer, `syn`, tree-sitter.
- The C4 model itself as a way to choose zoom levels.

# Related

- [Brief](/brief.md)
- [Wayfinder map](/wayfinder/map.md)
