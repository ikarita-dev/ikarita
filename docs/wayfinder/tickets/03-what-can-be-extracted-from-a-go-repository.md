---
type: Ticket
title: "What can be extracted from a Go repository?"
description: "Which exact facts about architecture can tools extract from a Go repository with no manual setup?"
ticket_type: research
status: open
blocked_by: []
timestamp: 2026-12-11T15:35:42+09:00
---

## Question

Which exact facts about architecture can tools extract from a Go repository with no manual setup?

Cover at least `go list -json`, `golang.org/x/tools/go/packages`, the call-graph packages in `x/tools`, `gopls` (and SCIP indexes), `go doc`, and tree-sitter. For each one establish:

- Which facts it gives: modules, packages, imports between them, exported items, doc comments, call relations.
- Whether it needs a full build, and how fast it is.
- Whether its output format is stable.
- Whether it can find entry points: HTTP routes, CLI commands (cobra and the standard `flag` package), MCP tools.

End with the same three lists as the Rust ticket, so the two can be compared.

## Related

- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
