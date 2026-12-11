---
type: Open Questions
title: Open questions
description: Questions about archiframe that are parked or not yet answered. A question leaves this file when the owner decides it; the decision then goes to the decision log.
tags: [archiframe, questions]
timestamp: 2026-12-11T15:28:17+09:00
---

# Parked on 2026-12-11

The owner asked to reach a shared understanding before more questions. These
were asked and not answered. They wait.

| # | Question | Agent's proposal (not a decision) |
| --- | --- | --- |
| O1 | Which views come first? | Structure (crates, modules, dependencies) and runtime flows first; data model and infrastructure later. |
| O2 | Are there two layers of truth? | Extracted facts (deterministic) and a narrative written by a language model, where each claim points to a fact. |
| O3 | What form does the tool take? | A Rust CLI plus a thin agent skill. |
| O4 | Build or adopt? | If research finds a tool that covers most of the need, adopt it and write only the missing part. |
| O5 | How is "always current" enforced on `development` and `main`? | A check that blocks a merge when the view is stale, as a git hook and in CI. |

# Raised by later answers

| # | Question | Why it is open |
| --- | --- | --- |
| O6 | Which licence? | Open source is decided (D16); the licence is not. |
| O7 | How is "impact" defined? | Static dependency ("B uses A") is exact. Runtime impact ("A writes a table that B reads") is harder to extract. |
| O8 | Which tool draws the interactive view? | PR Lens is an inspiration only (D15). |
| O9 | How does a contributor add a language? | Open source plus "other languages later" needs a clear boundary for language support. |
| O10 | Are pages, templates, forms and browser JavaScript parts on the map? | The owner's front ends are plain HTML, vanilla JavaScript and CSS, served by Rust or Go. They are part of "what does what", but they are not Rust or Go code. |
| O12 | In which words does the map speak? | The readers do not read code (D19). Code words (crate, module, handler) are exact but may mean nothing to a product manager. Product words (feature, what the user can do) are clear but cannot be extracted from code directly. |

# Related

- [Brief](/brief.md)
- [Decisions](/decisions.md)
- [Prior art](/prior-art.md)
