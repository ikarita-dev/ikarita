---
type: Ticket
title: "What is a part on the map?"
description: "What are the things the map shows, what are they called, and how many zoom levels are there?"
ticket_type: grilling
status: open
blocked_by: ["02", "03"]
timestamp: 2026-12-11T18:00:52+09:00
---

## Question

What are the things the map shows, what are they called, and how many zoom levels are there?

Candidates: repository, crate or package, module, entry point (MCP, UTCP, REST, CLI), data store, external service, page or template or form. Decide which of these are parts in v0, which words archiframe uses for them in both Rust and Go, and how the reader moves between levels. This fixes the glossary.

## Notes

Recorded 2026-12-11, from the session of
[ticket 05](/wayfinder/tickets/05-build-or-adopt.md).

- **Each part has a kind, and the view shows it.** In v0 the view shows
  groups and a shape for each kind of part (D29). The owner's example
  picture had a person, a browser page, a service, and a database drawn as a
  cylinder, inside named areas such as "Backend" and "Data stores". Decide
  the kinds here. The kind must come from extraction, not from a person.
- **Each part links to its place in the code** (D28). So a part must carry
  the path, and the line where that is known.
- **A database is a part** in the owner's picture of the problem. See the
  notes on [ticket 08](/wayfinder/tickets/08-what-does-impact-mean.md).

## Blocked by

- [What can be extracted from a Rust repository?](/wayfinder/tickets/02-what-can-be-extracted-from-a-rust-repository.md)
- [What can be extracted from a Go repository?](/wayfinder/tickets/03-what-can-be-extracted-from-a-go-repository.md)

## Related

- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
