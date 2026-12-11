---
type: Ticket
title: "How is freshness enforced?"
description: "What makes the view current on `development` and `main` without relying on an agent that remembers a rule?"
ticket_type: grilling
status: open
blocked_by: ["05", "09"]
timestamp: 2026-12-12T07:34:14+09:00
---

## Question

What makes the view current on `development` and `main` without relying on an agent that remembers a rule?

Candidates: a git hook, a CI check that blocks a merge, generation at commit time. Decide the mechanism, whether generated output is committed, and what happens to the parts that a language model wrote.

## Notes

Recorded 2026-12-12, from
[ticket 09](/wayfinder/tickets/09-who-writes-what-each-part-does.md).

- **No part of the map is written by a language model in v0** (D54). The
  description is the doc comment in the code (D52). So the same commit gives
  the same map, and a check can compare exactly. The last candidate question
  above, "what happens to the parts that a language model wrote", has this
  answer: there are none in v0.
- **Two signals need the git history** (D53): when a description last
  changed, and how many commits changed the part after that. A CI job often
  has only the last commit. Decide if these signals are in the committed
  output, or only in the interactive page.
- **The change view is only in the interactive page** (D40), so the "last
  looked" marker is not in a committed file.

## Blocked by

- [Build or adopt?](/wayfinder/tickets/05-build-or-adopt.md)
- [Who writes what each part does?](/wayfinder/tickets/09-who-writes-what-each-part-does.md)

## Related

- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
