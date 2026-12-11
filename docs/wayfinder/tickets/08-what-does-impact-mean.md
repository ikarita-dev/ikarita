---
type: Ticket
title: "What does impact mean?"
description: "When the map says a part impacts other parts, what exactly does it claim?"
ticket_type: grilling
status: open
blocked_by: ["02", "03", "06"]
timestamp: 2026-12-11T15:35:42+09:00
---

## Question

When the map says a part impacts other parts, what exactly does it claim?

A static dependency (B uses A) is exact. A runtime effect (A writes a table that B reads) is harder to extract. Decide which kinds of impact v0 shows, and how the reader can tell an exact claim from an inferred one.

## Blocked by

- [What can be extracted from a Rust repository?](/wayfinder/tickets/02-what-can-be-extracted-from-a-rust-repository.md)
- [What can be extracted from a Go repository?](/wayfinder/tickets/03-what-can-be-extracted-from-a-go-repository.md)
- [What is a part on the map?](/wayfinder/tickets/06-what-is-a-part-on-the-map.md)

## Related

- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
