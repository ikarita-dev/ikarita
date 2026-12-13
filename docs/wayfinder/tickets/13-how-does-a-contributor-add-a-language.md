---
type: Ticket
title: "How does a contributor add a language?"
description: "What is the boundary between the core of ikarita and the support for one language?"
x-wayfinder-type: grilling
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["06"]
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-12T14:23:17+09:00" }
verified: { by: "human:adusingi", at: "2026-12-13T10:29:16+09:00" }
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

## Answer

Resolved 2026-12-12. The owner decided, on the advice of the lead agent as
CTO.

**A language is one "reader", written in Rust, inside the one binary. A
reader gives facts only. The core does all the other work.**

```text
 the repository          the readers                the core
┌──────────────┐   ┌──────────────────────┐   ┌────────────────────────┐
│ Cargo.toml   │──►│ Rust reader          │──►│ joins the facts into   │
│ go.mod       │──►│ Go reader            │──►│ one map, draws the     │
│ wrangler     │──►│ Wrangler reader      │──►│ views, writes the      │
│ (later: …)   │──►│ (later: a new reader)│──►│ files, runs the check  │
└──────────────┘   └──────────────────────┘   └────────────────────────┘
                     gives facts only           does all the other work
```

| # | Decision |
| --- | --- |
| D74 | The code that reads one type of thing in a repository is a **reader**. v0 has three readers: Rust, Go and Wrangler. |
| D75 | In v0 **a reader is Rust code inside the one binary**. The tool runs no outside program as a reader. |
| D76 | **A reader gives facts only.** It never draws, writes a file, reads git, or decides how the map looks. The core does all of that. |
| D77 | **Each reader comes with small example repositories and the expected map for each.** The tests compare them. |
| D78 | **A reader can give a relation to a part of a different reader.** The core joins the two by a name that they share. |
| D79 | **The entry-point patterns of a framework are separate small units inside a reader**, and each pattern has its own example. |

**What a reader gives to the core:**

| Fact | From |
| --- | --- |
| How it recognises its files in a repository, with no configuration | D18, D57 |
| The parts, and which part contains which | D31, D33 |
| For each part: the word of its language, the stable name, the output, the description, and its place in the code | D32, D34, D36, D52, D28 |
| The relations "A uses B", each with: exact or approximate, how it was found, and its place in the code | D45, D48, D28 |
| The entry points and pages of a part, each with its interface type | D33 |
| The tags of a part | D35 |
| What the reader did not look for | D46 |

**The rules that each reader obeys:**

- No configuration file, no build of the code, no network (D57, D59).
- When a command of the language is missing, the reader says so, and the
  tool stops with no partial map (D59).
- The same code gives the same facts, in a fixed order. No value changes
  from run to run (D69, D72).
- A contributor gives the reader under the licence of ikarita (D65).

**Reasons:**

- **One word, "reader".** "Language support" is not correct for the
  Wrangler configuration, which is not a language. One word for all three
  keeps one boundary.
- **Inside the binary.** The tool stays one binary (D59). A hook runs the
  tool at each commit, and an outside program from an unknown author is a
  safety risk there. The tool and its readers always have the same version,
  so the check gives the same result on each computer.
- **Facts only.** A new reader gets all the views, the check and the page
  with no extra work. A change of the views never touches a reader.
- **Example repositories.** They prove that a reader gives the same output
  for the same code, and they show a contributor exactly what is expected.
- **A join by a shared name.** The Rust reader finds the binding name `DB`
  in the code. The Wrangler reader finds the D1 database with the binding
  `DB`. The core joins them into "this crate uses this database" (D45). No
  reader has to know a different reader.
- **A pattern is the small contribution.** A new language is rare, but a
  new framework is frequent. A contributor adds one pattern and one
  example, and does not touch the other code of the reader. This reduces
  the cost of Rust for a contributor.

**The cost that the owner accepted:** a contributor of a reader must write
Rust.

**Named as later, not decided:**

| Thing | Note |
| --- | --- |
| A reader as an outside program | Through the same door as the costly extraction layer (D25). It needs an answer for safety in a hook. |
| Readers for other languages | From contributors (D17). |
| A pattern as data, not code | If patterns become many. |

**Consequences for later tickets:**

- [Ticket 14](/wayfinder/tickets/14-what-does-the-map-look-like.md): the
  prototype can use the example repositories of D77 as its input. An
  example repository is public, so it must not contain code or names from
  a private repository.

## Blocked by

- [What is a part on the map?](/wayfinder/tickets/06-what-is-a-part-on-the-map.md)

## Related

- [Glossary](/glossary.md)
- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
