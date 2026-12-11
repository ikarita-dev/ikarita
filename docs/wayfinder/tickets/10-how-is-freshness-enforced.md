---
type: Ticket
title: "How is freshness enforced?"
description: "What makes the view current on `development` and `main` without relying on an agent that remembers a rule?"
ticket_type: grilling
status: open
blocked_by: ["05", "09"]
timestamp: 2026-12-11T15:35:42+09:00
---

## Question

What makes the view current on `development` and `main` without relying on an agent that remembers a rule?

Candidates: a git hook, a CI check that blocks a merge, generation at commit time. Decide the mechanism, whether generated output is committed, and what happens to the parts that a language model wrote.

## Blocked by

- [Build or adopt?](/wayfinder/tickets/05-build-or-adopt.md)
- [Who writes what each part does?](/wayfinder/tickets/09-who-writes-what-each-part-does.md)

## Related

- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
