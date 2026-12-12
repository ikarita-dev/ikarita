---
type: Ticket
title: "Which licence?"
description: "Under which open-source licence is archiframe published?"
ticket_type: grilling
status: open
blocked_by: ["05"]
timestamp: 2026-12-12T09:35:15+09:00
---

## Question

Under which open-source licence is archiframe published?

Open source from the start is decided. The licence must also be compatible with anything archiframe adopts.

## Notes

Recorded 2026-12-12, from
[ticket 11](/wayfinder/tickets/11-what-form-does-the-tool-take.md).

- **Three things carry the licence** (D55, D60, D61): the binary, the skill
  text inside it, and the page that `open` writes. The page contains
  script and style of archiframe, and a developer can share that page
  (ticket 15) or commit it. The licence must permit this with no burden on
  the developer.
- **The tool is written in Rust** (D56). The licences of the Rust libraries
  that it uses must be compatible with the chosen licence.

## Blocked by

- [Build or adopt?](/wayfinder/tickets/05-build-or-adopt.md)

## Related

- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
