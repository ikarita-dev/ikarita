---
type: Ticket
title: "How is freshness enforced?"
description: "What makes the view current on `development` and `main` without relying on an agent that remembers a rule?"
ticket_type: grilling
status: open
blocked_by: ["05", "09"]
timestamp: 2026-12-12T09:54:28+09:00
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

Recorded 2026-12-12, during
[ticket 11](/wayfinder/tickets/11-what-form-does-the-tool-take.md).

- **The owner's first idea**: when a developer or an agent makes a commit,
  the tool sees the commit and updates the map. This is the candidate
  "generation at commit time". Weigh it first.
- **Two limits of a git hook to weigh**: a commit can skip a hook
  (`--no-verify`), and a hook is installed in each clone, which D18 (no
  manual setup for each repository) does not permit as a manual step.
- **The interactive page reads the code when it opens**, so it is current
  also for work that is not committed. The mechanism of this ticket is for
  the committed output only.

Recorded 2026-12-12, from the answer of
[ticket 11](/wayfinder/tickets/11-what-form-does-the-tool-take.md).

- **The commands exist** (D57): `map` writes the map, and `check` fails
  when the committed map is not the map that the code gives. A hook can run
  `map`, and a CI job can run `check`. This ticket can change `check`, and
  can add a command that installs the hook.
- **This ticket decides the folder** that the tool writes into a
  repository. The name of the product appears there. The name is now
  "ikarita" (D62).
- **The tool is fast and safe for a hook** (D59): it never builds the code
  and never uses the network. Measured: `cargo metadata --no-deps` 0.07 s,
  `go list` 0.09 s.
- **A CI job needs the `cargo` or `go` command** of the repository on its
  machine (D59). When one is missing, the tool stops and writes no partial
  map.

## Blocked by

- [Build or adopt?](/wayfinder/tickets/05-build-or-adopt.md)
- [Who writes what each part does?](/wayfinder/tickets/09-who-writes-what-each-part-does.md)

## Related

- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
