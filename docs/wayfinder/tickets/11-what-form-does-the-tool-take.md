---
type: Ticket
title: "What form does the tool take?"
description: "What does a developer install and run: a command-line tool, an agent skill, or both?"
ticket_type: grilling
status: open
blocked_by: ["05"]
timestamp: 2026-12-12T07:34:14+09:00
---

## Question

What does a developer install and run: a command-line tool, an agent skill, or both?

It must work with no manual setup for each repository. Decide the form, the language it is written in, and the first commands. The owner asked the lead agent, as CTO, to advise whether a framework, a skill, or both is the best solution.

## Notes

Recorded 2026-12-12, from
[ticket 09](/wayfinder/tickets/09-who-writes-what-each-part-does.md).

- **The language model writes into the code, not into the map** (D54). When
  a description is missing or old, an agent writes or corrects the doc
  comment through a normal commit. Decide if archiframe ships a skill that
  does this work, and if it is in v0.
- **The name "archiframe" can change** (D30). The command name and the
  folder that the tool writes into a repository are the places where the
  name matters. Keep the name in one place.

## Blocked by

- [Build or adopt?](/wayfinder/tickets/05-build-or-adopt.md)

## Related

- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
