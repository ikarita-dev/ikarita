---
type: Ticket
title: "Build or adopt?"
description: "Does ikarita adopt an existing tool and add the missing part, or is it built new?"
x-wayfinder-type: grilling
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["01", "02", "03"]
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-12T09:54:28+09:00" }
verified: { by: "human:adusingi", at: "2026-12-13T10:29:16+09:00" }
---

## Question

Does ikarita adopt an existing tool and add the missing part, or is it built new?

The research shows what existing tools cover and how hard extraction is. Decide how much of ikarita is new work, and which existing pieces it stands on.

## Blocked by

- [What do existing tools already do?](/wayfinder/tickets/01-what-do-existing-tools-already-do.md)
- [What can be extracted from a Rust repository?](/wayfinder/tickets/02-what-can-be-extracted-from-a-rust-repository.md)
- [What can be extracted from a Go repository?](/wayfinder/tickets/03-what-can-be-extracted-from-a-go-repository.md)

## Answer

Resolved 2026-12-11. The owner decided on the recommendation of the lead agent.

**ikarita is built as a new core. It adopts small, stable pieces below the
core. It adopts no complete tool.**

| Decision | What the owner decided | # |
| --- | --- | --- |
| The core | New. ikarita has its own extraction logic. It is not a fork of a code graph for agents, and it does not run one as an engine. | D24 |
| The foundation for extraction | v0 stands only on the cheap and exact layer: `cargo metadata`, `go list`, a parse of the source (`syn`, tree-sitter), and the Wrangler configuration. The costly layer (rust-analyzer, rustdoc JSON, call graphs) is not in v0. The design keeps a place for it as an optional source later. | D25 |
| The views | ikarita draws its own views. It does not produce a model for LikeC4 or Structurizr to draw. One exception: the markdown view uses Mermaid, because GitHub draws only Mermaid. | D26 |
| The model | ikarita has its own model of parts and relations. The C4 model, the Structurizr DSL and SCIP are not its base. Export to other tools is later than v0. | D27 |

**Reasons:**

- The six gaps of [ticket 01](/wayfinder/tickets/01-what-do-existing-tools-already-do.md)
  are the product. An adopted tool gives only the parts that are already solved.
- The closest tools store functions and calls. ikarita needs crates,
  packages and modules with stable names. To change that level in a fork is
  to rewrite its core.
- A fork must follow each release of its parent, and these tools release
  every few weeks. An engine makes ikarita depend on a database format
  that another project can change, and the user must install a second tool.
- `cargo metadata` has a written compatibility promise and runs in 0.1 s.
  `go list` runs in 0.6 s. The rust-analyzer API is declared unstable and
  changes each week.
- The existing viewers have no view for "changed since I last looked" and no
  computed impact view. LikeC4 needs React and Node.js; Structurizr needs
  Java. The share link must open the same view at the same part (D23), and
  that is certain only when the view belongs to ikarita.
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

## Also decided in this session

The owner showed an example of the result that the owner wants later: a
sequence view in the style of LikeC4, with parts in named areas, a shape for
each kind of part, and one request drawn as numbered steps. The owner said
that the emphasis of ikarita is the graphic diagram, with links to the code.

| Decision | What the owner decided | # |
| --- | --- | --- |
| Link to code | In v0, each part and each relation in a view links to its place in the code. | D28 |
| Flow view | The flow view (numbered steps of one request) is a goal after v0. v0 shows the structure, with groups and a shape for each kind of part. | D29 |

**Reasons:**

- A link is cheap and exact: ikarita already knows the file and line of
  each crate, package, module and entry point.
- The steps of a request come from call relations between parts. D25 keeps
  call graphs out of v0. A flow view without exact facts is a guess.
- The kind of a part comes from extraction: a database from the Wrangler
  configuration, a binary or a library from `cargo metadata`.
- The example is not a requirement to use LikeC4. D26 and D27 stay as they
  are. Export to LikeC4 (later than v0) is one path to that exact picture.

Notes are on tickets
[06](/wayfinder/tickets/06-what-is-a-part-on-the-map.md),
[07](/wayfinder/tickets/07-which-views-does-v0-show.md) and
[14](/wayfinder/tickets/14-what-does-the-map-look-like.md).

## Related

- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
