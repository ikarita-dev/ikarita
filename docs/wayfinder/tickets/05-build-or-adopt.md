---
type: Ticket
title: "Build or adopt?"
description: "Does archiframe adopt an existing tool and add the missing part, or is it built new?"
ticket_type: grilling
status: resolved
blocked_by: ["01", "02", "03"]
timestamp: 2026-12-11T17:50:45+09:00
---

## Question

Does archiframe adopt an existing tool and add the missing part, or is it built new?

The research shows what existing tools cover and how hard extraction is. Decide how much of archiframe is new work, and which existing pieces it stands on.

## Blocked by

- [What do existing tools already do?](/wayfinder/tickets/01-what-do-existing-tools-already-do.md)
- [What can be extracted from a Rust repository?](/wayfinder/tickets/02-what-can-be-extracted-from-a-rust-repository.md)
- [What can be extracted from a Go repository?](/wayfinder/tickets/03-what-can-be-extracted-from-a-go-repository.md)

## Answer

Resolved 2026-12-11. The owner decided on the recommendation of the lead agent.

**archiframe is built as a new core. It adopts small, stable pieces below the
core. It adopts no complete tool.**

| Decision | What the owner decided | # |
| --- | --- | --- |
| The core | New. archiframe has its own extraction logic. It is not a fork of a code graph for agents, and it does not run one as an engine. | D24 |
| The foundation for extraction | v0 stands only on the cheap and exact layer: `cargo metadata`, `go list`, a parse of the source (`syn`, tree-sitter), and the Wrangler configuration. The costly layer (rust-analyzer, rustdoc JSON, call graphs) is not in v0. The design keeps a place for it as an optional source later. | D25 |
| The views | archiframe draws its own views. It does not produce a model for LikeC4 or Structurizr to draw. One exception: the markdown view uses Mermaid, because GitHub draws only Mermaid. | D26 |
| The model | archiframe has its own model of parts and relations. The C4 model, the Structurizr DSL and SCIP are not its base. Export to other tools is later than v0. | D27 |

**Reasons:**

- The six gaps of [ticket 01](/wayfinder/tickets/01-what-do-existing-tools-already-do.md)
  are the product. An adopted tool gives only the parts that are already solved.
- The closest tools store functions and calls. archiframe needs crates,
  packages and modules with stable names. To change that level in a fork is
  to rewrite its core.
- A fork must follow each release of its parent, and these tools release
  every few weeks. An engine makes archiframe depend on a database format
  that another project can change, and the user must install a second tool.
- `cargo metadata` has a written compatibility promise and runs in 0.1 s.
  `go list` runs in 0.6 s. The rust-analyzer API is declared unstable and
  changes each week.
- The existing viewers have no view for "changed since I last looked" and no
  computed impact view. LikeC4 needs React and Node.js; Structurizr needs
  Java. The share link must open the same view at the same part (D23), and
  that is certain only when the view belongs to archiframe.
- The existing model formats have no place for "changed", for "last looked",
  or for the source of each fact.

**Consequences for later tickets:**

- In v0, relations between Rust modules come from a parse of `use` lines, not
  from a type-check. They are an approximation. Relations between crates and
  between Go packages are exact.
  [Ticket 06](/wayfinder/tickets/06-what-is-a-part-on-the-map.md) and
  [ticket 08](/wayfinder/tickets/08-what-does-impact-mean.md) decide how the
  view shows this difference.
- The drawing technique for the interactive view stays open for
  [ticket 14](/wayfinder/tickets/14-what-does-the-map-look-like.md).
- The owner's picture of the problem shows a database as a part and marks it
  as impacted. This is recorded as a note on
  [ticket 08](/wayfinder/tickets/08-what-does-impact-mean.md).

## Related

- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
