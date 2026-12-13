---
type: Ticket
title: "What does impact mean?"
description: "When the map says a part impacts other parts, what exactly does it claim?"
x-wayfinder-type: grilling
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["02", "03", "06"]
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-12T09:54:28+09:00" }
verified: { by: "human:adusingi", at: "2026-12-13T10:29:16+09:00" }
---

## Question

When the map says a part impacts other parts, what exactly does it claim?

A static dependency (B uses A) is exact. A runtime effect (A writes a table that B reads) is harder to extract. Decide which kinds of impact v0 shows, and how the reader can tell an exact claim from an inferred one.

## Notes

Recorded 2026-12-11, while [ticket 05](/wayfinder/tickets/05-build-or-adopt.md)
was resolved. The owner agreed to decide these points here.

The owner drew this picture of the problem:

```text
┌────────┐        ┌─────────┐        ┌────────┐
│  api   │ ─────► │ billing │ ─────► │   db   │
└────────┘        └─────────┘        └────────┘
                  changed here       impacted, because
                                     billing writes to it
```

- **Impact has two directions.** The [Brief](/brief.md) says: if a part
  changes, show the parts that depend on it. In the picture that is `api`.
  The picture marks `db`, which is the other direction: the parts that the
  changed part uses. Decide which directions v0 shows, and how the view names
  each one.
- **A database is a part.** `db` is declared in configuration, not in Rust or
  Go code. See "Architecture that lives in configuration" in the
  [Wayfinder map](/wayfinder/map.md).
- **A limit from the research.** ikarita can find that a Worker has a D1
  database, and which code uses that binding. It cannot find which SQL tables
  a part writes to, because table names are inside query strings.
- **Exact and approximate relations.** In v0, relations between Rust modules
  come from a parse of `use` lines (D25). They are an approximation. Relations
  between crates and between Go packages are exact.
- **From [ticket 07](/wayfinder/tickets/07-which-views-does-v0-show.md).**
  The impact view is the structure view with a colour on the parts related
  to one selected part (D38). In the change view, a change inside a part
  shows on the part (D44). Decide whether impact follows the same rule. One
  real level had 31 parts and about 140 relations, so the answer must work
  at that size.

## Blocked by

- [What can be extracted from a Rust repository?](/wayfinder/tickets/02-what-can-be-extracted-from-a-rust-repository.md)
- [What can be extracted from a Go repository?](/wayfinder/tickets/03-what-can-be-extracted-from-a-go-repository.md)
- [What is a part on the map?](/wayfinder/tickets/06-what-is-a-part-on-the-map.md)

## Answer

Resolved 2026-12-11. The owner decided on the recommendation of the lead agent.
The words are in the [Glossary](/glossary.md).

**In v0, impact makes one modest and true claim: "this part uses that part
in the code". The view shows it in both directions and says how each
relation was found.**

| Decision | What the owner decided | # |
| --- | --- | --- |
| The relation | v0 has one relation, "A uses B". It comes only from the four facts in the table below. | D45 |
| What the map did not look for | The map says it in words, for example "calls over the network are not shown". | D46 |
| Two directions | The impact view shows both directions for the selected part, each with its own name and colour: **used by** (the parts that use it, which can break when it changes) and **uses** (the parts that it uses). | D47 |
| Exact and approximate | An exact relation is a solid line. An approximate relation is a dashed line. The card says how each relation was found. No relation in v0 comes from a language model. | D48 |
| Direct and indirect | The impact view shows both: a strong colour for direct, a light colour for indirect. The picture of neighbours in the markdown shows the direct parts, with the number of indirect parts. | D49 |
| Relations and the tree | A relation between two parts inside shows on the parts that contain them. This is the same rule as for a change (D44). | D50 |
| Change and impact together | The change view also marks, with a third colour, the parts that **may be affected**: a part that directly uses a changed part, and a data store that a changed part uses. The words are always "may be affected". | D51 |

**The four facts that make a relation (D45):**

| Fact in the code | Relation | Exact? |
| --- | --- | --- |
| A Cargo dependency (normal dependencies only) | crate uses crate | Yes |
| A Go import | Go package uses Go package | Yes |
| A `use` line or a path in Rust code | module uses module, or module uses crate | Approximation |
| A binding name written as text in the code | part uses data store | Yes |

Not relations in v0: a call over the network, the SQL tables that a part
reads or writes, and a call through a trait. Cargo dependencies for tests
and for build scripts do not count, because tests and build scripts are not
parts (D35).

**Reasons:**

- The two directions answer two questions: "what can I break?" and "what
  does this depend on?". The [Brief](/brief.md) asks the first. The owner's
  picture of the problem (see Notes) also shows the second.
- The reader must know which arrows to trust fully. In a Rust crate, the
  relations between modules are dashed, and the relations between crates
  are solid (D25).
- Measured on one real repository of the owner: two modules are each used
  by about 20 of 31. The indirect parts of one part can be almost all of
  the map, so indirect has a light colour, and "may be affected" is direct
  only.
- Without D50, the picture of a high level would have almost no arrows.
- D51 is the owner's picture of the problem. It joins two of the four
  questions in one view, and the claim stays true: the code of one part
  names the changed part.
- A reader takes "no arrow" as "no connection". D46 prevents that.

**Limits in v0, measured on the same repository:**

- The code takes the database binding in one place only, in the Worker
  crate. 18 modules of the main crate reach the database through an
  internal module. So the exact relation to the data store starts at the
  Worker crate, and a change in one of those 18 modules does not mark the
  data store as "may be affected".
- A Go command-line tool calls the server over HTTP at run time. No import
  connects them, so the map shows no relation between the two.
- v0 cannot tell a read from a write.

**Consequences for later tickets:**

- [Ticket 14](/wayfinder/tickets/14-what-does-the-map-look-like.md) is now
  unblocked. The prototype must show all of these marks together and stay
  readable: selected, used by, uses, direct and indirect, changed, may be
  affected, solid and dashed lines, and the sentence of D46.
- The relations that v0 does not find are a new open point on the
  [Wayfinder map](/wayfinder/map.md).

## Related

- [Glossary](/glossary.md)
- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
