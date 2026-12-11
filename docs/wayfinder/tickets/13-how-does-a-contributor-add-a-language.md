---
type: Ticket
title: "How does a contributor add a language?"
description: "What is the boundary between the core of archiframe and the support for one language?"
ticket_type: grilling
status: open
blocked_by: ["06"]
timestamp: 2026-12-12T07:34:14+09:00
---

## Question

What is the boundary between the core of archiframe and the support for one language?

Rust and Go come first. Other people must be able to add a language without changing the core. Decide what a language support must provide.

## Notes

Recorded 2026-12-12, from
[ticket 09](/wayfinder/tickets/09-who-writes-what-each-part-does.md).

- **What a language must give.** From the tickets resolved so far, a new
  language must say: which things are parts and how they are inside each
  other (D31, D33); the stable name of each part (D34); its output (D36);
  the facts that make a relation, and if each is exact or approximate (D45,
  D48); the patterns for entry points (D33); the tags (D35); and where the
  description of a part comes from (D52).

## Blocked by

- [What is a part on the map?](/wayfinder/tickets/06-what-is-a-part-on-the-map.md)

## Related

- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
