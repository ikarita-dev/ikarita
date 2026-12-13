---
type: Ticket
title: "Which views does v0 show?"
description: "Which views of the architecture are in v0, and which come later?"
x-wayfinder-type: grilling
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["06"]
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-12T09:54:28+09:00" }
verified: { by: "human:adusingi", at: "2026-12-13T10:29:16+09:00" }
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
- **The emphasis is graphic.** The owner said that the centre of ikarita
  is the diagram, with links to the code (D28).

## Blocked by

- [What is a part on the map?](/wayfinder/tickets/06-what-is-a-part-on-the-map.md)

## Answer

Resolved 2026-12-11. The owner decided on the recommendation of the lead agent.
The words are in the [Glossary](/glossary.md).

**v0 has one map and three views of it. A part stays in the same place in
all three views.**

| View | Question of the Brief | What the reader sees |
| --- | --- | --- |
| Structure view | What is the architecture now? | The parts of one level, with their kind and output. |
| Change view | What changed? | The same picture. Parts that are new, changed or removed have a colour. |
| Impact view | What does each part impact? | The same picture. The reader selects one part, and the parts related to it have a colour. |

"What does each part do?" is not a view. It is text on the part, in every view.

| Decision | What the owner decided | # |
| --- | --- | --- |
| The views in v0 | The structure view, the change view and the impact view. A part stays in the same place in all three. | D38 |
| The views for later | The flow view (D29), the data view (tables of a data store and the parts that use them), and the deployment view (environments, servers, scheduled jobs). | D39 |
| Which view is in which place | The interactive page has all three views. The markdown in the repository has the structure view, and for each part a small picture of its neighbours: what it uses and what uses it. The change view is not in the committed markdown. | D40 |
| Opening a part | Each part with parts inside has its own picture. "Open" goes to that picture, and a path at the top (repository › crate › module) goes back. The markdown has one page for each part with parts inside, with links between the pages. | D41 |
| Where the reader starts | At level 1. A level with only one code part opens that part automatically. | D42 |
| The card of a part | A selected part shows a card, in every view: its name, kind and output; what it does; its tags; its entry points by interface type and its pages; what it uses and what uses it; the link to its code. The markdown has the same items as a section for each part. | D43 |
| A change inside a part | In the change view, a part has the "changed" colour when a part inside it changed. The reader follows the colour down to the place. | D44 |

**Reasons:**

- Three views match three of the four questions of the Brief, and the fourth
  is text on each part. The reader learns one picture; after that, a colour
  says what is new.
- Measured on one real repository of the owner: inside one crate, 31
  top-level modules and about 140 relations between them (a rough count from
  a text search). A picture with all the arrows is not readable. The reader
  must be able to ask about one part: that is the impact view, and in the
  markdown the small picture of neighbours.
- "Since I last looked" (D8) belongs to one person. A committed file is the
  same for everybody, so it cannot hold a personal marker.
- The data view and the deployment view need parts that v0 does not have:
  tables, external services, deployment units. See the list for later on
  [ticket 06](/wayfinder/tickets/06-what-is-a-part-on-the-map.md).
- One picture for each part keeps each picture small, and it needs no groups
  (D37). The owner asked whether groups are needed here. They are not: that
  a part contains parts is already the tree (D31).
- Without D44, level 1 would show no change, and the reader would open every
  part to find where the agents worked.

**Consequences for later tickets:**

- [Ticket 08](/wayfinder/tickets/08-what-does-impact-mean.md): decide whether
  impact follows the same rule as D44 (a relation of a part inside shows on
  the part).
- [Ticket 09](/wayfinder/tickets/09-who-writes-what-each-part-does.md): the
  text shows on the card and in the markdown section of each part (D43).
- [Ticket 14](/wayfinder/tickets/14-what-does-the-map-look-like.md): the
  prototype must show a level with about 30 parts and about 140 relations,
  and prove that the picture stays readable. It must also show, in the
  picture of the inside of a part, the related parts that are outside it.
- [Ticket 15](/wayfinder/tickets/15-how-is-a-view-shared-with-a-team.md):
  the link must hold the view, the open part and the selected part (D23).
- The change view is only in the interactive page in v0, so the "last
  looked" marker does not need to be in a committed file.

## Related

- [Glossary](/glossary.md)
- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
