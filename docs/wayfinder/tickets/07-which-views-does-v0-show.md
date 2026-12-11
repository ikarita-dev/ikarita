---
type: Ticket
title: "Which views does v0 show?"
description: "Which views of the architecture are in v0, and which come later?"
ticket_type: grilling
status: open
blocked_by: ["06"]
timestamp: 2026-12-11T22:06:20+09:00
---

## Question

Which views of the architecture are in v0, and which come later?

Candidates: structure (parts and their dependencies), runtime flows (what happens on a request, step by step), data model, infrastructure and deployment. Decide the v0 set.

## Notes

Recorded 2026-12-11, from the session of
[ticket 05](/wayfinder/tickets/05-build-or-adopt.md).

- **The flow view is after v0** (D29). The owner showed an example: one
  request drawn as numbered steps through the parts ("opens in browser",
  "validates bearer token", "requests session data"). The owner wants this
  kind of view later. It is not in v0, because the steps come from call
  relations, and v0 does not use call graphs (D25). So "runtime flows" in the
  candidates above is already decided: later.
- **v0 shows the structure**, with a shape for each kind of part (D29).
  Groups are not in v0 (D37). The other candidates stay open for this
  ticket.
- **The structure is a tree of parts** (D31). The reader opens a part to see
  the parts inside it. A repository with one crate must open it at the
  start; decide how.
- **The emphasis is graphic.** The owner said that the centre of archiframe
  is the diagram, with links to the code (D28).

## Blocked by

- [What is a part on the map?](/wayfinder/tickets/06-what-is-a-part-on-the-map.md)

## Related

- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
