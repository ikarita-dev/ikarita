---
type: Ticket
title: "How does a contributor add a language?"
description: "What is the boundary between the core of ikarita and the support for one language?"
x-wayfinder-type: grilling
x-wayfinder-status: open
x-wayfinder-blocked-by: ["06"]
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-12T13:46:02+09:00" }
---

## Question

What is the boundary between the core of ikarita and the support for one language?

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

Recorded 2026-12-12, from
[ticket 11](/wayfinder/tickets/11-what-form-does-the-tool-take.md).

- **The tool is written in Rust** (D56). Decide if a contributor adds a
  language as Rust code inside the tool, or through a different boundary,
  for example a program that the tool runs. Rust is harder for an outside
  contributor than Go; this ticket can reduce that cost.
- **Rules that each language must obey** (D57, D59): no configuration
  file; no build of the code; no network; when a command of the language
  is missing, the tool stops and writes no partial map.

Recorded 2026-12-12, from
[ticket 12](/wayfinder/tickets/12-which-licence.md).

- **A contributor gives their work under the same licence**,
  `MIT OR Apache-2.0`, with no agreement to sign (D63, D65).

Recorded 2026-12-12, from
[ticket 10](/wayfinder/tickets/10-how-is-freshness-enforced.md).

- **The same code must give the same output, in a fixed order** (D69, D72).
  The check compares the committed map exactly (D68), so the support for a
  language cannot use a value that changes from run to run, such as a time
  or the order of a hash map.

## Blocked by

- [What is a part on the map?](/wayfinder/tickets/06-what-is-a-part-on-the-map.md)

## Related

- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
