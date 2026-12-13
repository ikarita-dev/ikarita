---
type: Ticket
title: "Which licence?"
description: "Under which open-source licence is ikarita published?"
x-wayfinder-type: grilling
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["05"]
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-12T13:02:33+09:00" }
verified: { by: "human:adusingi", at: "2026-12-13T10:29:16+09:00" }
---

## Question

Under which open-source licence is ikarita published?

Open source from the start is decided. The licence must also be compatible with anything ikarita adopts.

## Notes

Recorded 2026-12-12, from
[ticket 11](/wayfinder/tickets/11-what-form-does-the-tool-take.md).

- **Three things carry the licence** (D55, D60, D61): the binary, the skill
  text inside it, and the page that `open` writes. The page contains
  script and style of ikarita, and a developer can share that page
  (ticket 15) or commit it. The licence must permit this with no burden on
  the developer.
- **The tool is written in Rust** (D56). The licences of the Rust libraries
  that it uses must be compatible with the chosen licence.

## Answer

Resolved 2026-12-12. The owner decided, on the advice of the lead agent as
CTO.

**ikarita has the double licence `MIT OR Apache-2.0`.**

| # | Decision |
| --- | --- |
| D63 | All things in the repository have the double licence **`MIT OR Apache-2.0`**: the tool, the skill text and the design record. |
| D64 | **The map of a repository belongs to the owner of that repository.** The licence of ikarita does not apply to it. The tool writes the licence notice of its own script into the page, as one comment line. |
| D65 | **A contributor gives their work under the same licence.** There is no separate agreement to sign. |

**Reasons:**

- **It is the convention of Rust.** Rust itself and most crates use this
  double licence, so Rust developers and companies accept it with no legal
  review.
- **It puts no burden on the page.** The page that `open` writes contains
  script and style of ikarita (D61). A copyleft licence can make demands on
  such a page. A permissive licence asks only for the notice, and the tool
  writes the notice itself.
- **Apache-2.0 gives protection for patents. MIT is short and simple.** The
  user takes the one that fits.
- **It is compatible with the libraries.** The Rust libraries that the tool
  will probably use have the licence MIT, or MIT and Apache-2.0. The `go`
  and `cargo` commands are run as programs, so their licences do not apply
  to ikarita.
- **The output is like the output of a compiler.** The licence of a compiler
  does not apply to the programs that it makes.
- **No agreement to sign.** A signed agreement stops many small
  contributions. The Apache-2.0 text already says that a contribution has
  the licence of the work.

**The cost that the owner accepted:** a company can take the code and sell a
hosted version, and give nothing back. If that matters later, the hosted
service of ticket 15 can have a stricter licence in its own repository.

**In the repository:** the files `LICENSE-MIT` and `LICENSE-APACHE`, and the
sections "Licence" and "Contribution" of the `README.md`. The copyright
line names "The ikarita contributors".

**A limit:** this is an engineering decision, not legal advice.

**Consequences for later tickets:**

- [Ticket 13](/wayfinder/tickets/13-how-does-a-contributor-add-a-language.md):
  a contributor of a language gives the work under the same licence (D65).
- [Ticket 14](/wayfinder/tickets/14-what-does-the-map-look-like.md): a
  library inside the page must have a permissive licence, and the page
  carries the notices (D64).
- [Ticket 15](/wayfinder/tickets/15-how-is-a-view-shared-with-a-team.md):
  decide if a hosted service has the same licence or a stricter one.

## Blocked by

- [Build or adopt?](/wayfinder/tickets/05-build-or-adopt.md)

## Related

- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
