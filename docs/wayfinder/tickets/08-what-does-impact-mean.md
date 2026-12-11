---
type: Ticket
title: "What does impact mean?"
description: "When the map says a part impacts other parts, what exactly does it claim?"
ticket_type: grilling
status: open
blocked_by: ["02", "03", "06"]
timestamp: 2026-12-11T22:50:41+09:00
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
- **A limit from the research.** archiframe can find that a Worker has a D1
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

## Related

- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
