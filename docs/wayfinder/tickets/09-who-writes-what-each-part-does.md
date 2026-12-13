---
type: Ticket
title: "Who writes what each part does?"
description: "Where does the explanation of each part come from, and how does it stay true to the code?"
x-wayfinder-type: grilling
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["06"]
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-12T09:54:28+09:00" }
verified: { by: "human:adusingi", at: "2026-12-13T10:29:16+09:00" }
---

## Question

Where does the explanation of each part come from, and how does it stay true to the code?

Candidates: doc comments already in the code, a language model that writes from extracted facts, or both. Decide the source, when it is refreshed, and what the reader sees when an explanation is older than the code it describes.

## Blocked by

- [What is a part on the map?](/wayfinder/tickets/06-what-is-a-part-on-the-map.md)

## Answer

Resolved 2026-12-12. The owner decided on the recommendation of the lead agent.

**In v0, the description of a part comes from the doc comments in the code.
ikarita reads it and never invents it. A language model can help, but it
writes into the code, not into the map.**

| Decision | What the owner decided | # |
| --- | --- | --- |
| The source | The description of a part is its doc comment in the code. A part without a doc comment says "no description in the code", and the map shows the number of parts without a description. | D52 |
| When the description is older than the code | The card shows when the description last changed, and how many commits changed the part after that. In the change view, a changed part whose description did not change has a small mark: "description not updated". | D53 |
| The place of the language model | No text from a language model goes directly into the map in v0. When a description is missing or old, an agent writes or corrects the doc comment in the code, through a normal commit that a person can review. | D54 |

**Where the description of each kind comes from (D52):**

| Kind | Source |
| --- | --- |
| Rust module | The `//!` doc comment at the top of its file. |
| Crate | The `description` in `Cargo.toml`, and the doc comment at the top of its root file. |
| Go package | The package doc comment. |
| Data store | No doc comment. Its description is its facts: the type, the binding name, the database name and the environments. |

The box shows the first sentence. The card shows the full text.

**Reasons:**

- Measured on nine Rust repositories and three Go modules of the owner: in
  seven of the nine, 91% to 100% of the modules already have a doc comment;
  the two others have 59% and 66%. Two of the three Go modules have a doc
  comment on every package; the third on 5 of 11. The agents write this text
  when they write the code.
- The text is next to the code. It changes in the same commit, and a person
  reviews it in the same pull request.
- The whole map is then a result of the code alone: the same commit gives
  the same map. It costs no tokens and needs no account with a model
  provider.
- A missing description is visible, so it gets fixed in the right place.
- ikarita cannot know if an old text is wrong. It can show that agents
  changed a part and did not touch its description. Both signals of D53 are
  exact facts from git.
- With D54, text from a model has the same path as all other code: a diff, a
  review and a history. The map has one source of truth.
- This closes gap 6 of
  [ticket 01](/wayfinder/tickets/01-what-do-existing-tools-already-do.md)
  for v0: the description is neither a separate hand-written document nor an
  unchecked text from a model, and the card shows it beside the extracted
  facts.

**How this sharpens D10:** D10 allowed a language-model explanation layer on
demand. In v0 that layer does not write into the map. It writes doc comments.

**Consequences for later tickets:**

- [Ticket 10](/wayfinder/tickets/10-how-is-freshness-enforced.md) is now
  unblocked. The map has no part written by a language model, so the check
  can be exact. One point to decide there: the two signals of D53 need the
  git history, and a CI job often has only the last commit.
- [Ticket 11](/wayfinder/tickets/11-what-form-does-the-tool-take.md) decides
  if ikarita ships a skill that writes or corrects doc comments.
- [Ticket 13](/wayfinder/tickets/13-how-does-a-contributor-add-a-language.md):
  each language must say where the description of a part comes from.
- [Ticket 14](/wayfinder/tickets/14-what-does-the-map-look-like.md): the
  prototype shows the first sentence on the box, the full text on the card,
  the state "no description in the code", and the mark "description not
  updated".
- Doc comments are written for developers. The readers after v0 (D21) will
  need simpler text from a language model. The model keeps a place for a
  second source of the description.

## Related

- [Glossary](/glossary.md)
- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
