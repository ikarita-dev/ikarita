---
type: Ticket
title: "What does the map look like?"
description: "What does a developer see when they open the map of a real repository, with a change and its impact highlighted?"
x-wayfinder-type: prototype
x-wayfinder-status: claimed
x-wayfinder-blocked-by: ["04", "07", "08"]
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-12T18:03:45+09:00" }
---

## Question

What does a developer see when they open the map of a real repository, with a change and its impact highlighted?

Make a rough, concrete view of one real Rust repository in two or three candidate forms, so the owner can react. This settles the tool behind the interactive view and the form of the markdown view. The interactive view must work both as a local file and behind a web link that a team member opens (D22), so the prototype shows it in both places.

## Notes

Recorded 2026-12-11, from the session of
[ticket 05](/wayfinder/tickets/05-build-or-adopt.md).

- **The owner's example of the result.** A sequence view in the style of
  LikeC4: parts in named areas, a shape and a technology label for each kind
  of part, and numbered steps between them. It is an example of the quality
  the owner wants, not a requirement to use a tool (D15, D26).
- **The prototype shows a shape for each kind of part** (D29) and its
  output: library, binary, Worker or desktop app (D36). Groups are not in
  v0 (D37), so the prototype must show how the inside of an open part is
  drawn without them.
- **A Go package shows its short path** inside the Go module, in one flat
  list (D31).
- **Entry points and pages are lists on a part**, with a badge for each
  interface type (D33). The prototype shows this list.
- **Each part and each relation links to its place in the code** (D28). The
  prototype shows this link.
- **The flow view is after v0** (D29). The prototype does not need it.
- **From [ticket 07](/wayfinder/tickets/07-which-views-does-v0-show.md).**
  Three views of one map, with each part in the same place in all three
  (D38). Each part with parts inside has its own picture, with a path at
  the top to go back (D41). A selected part shows a card (D43). The markdown
  has the structure view and a small picture of the neighbours of each part
  (D40).
- **The hard case.** One real level had 31 parts and about 140 relations.
  The prototype must show a level of that size and prove that the picture
  stays readable. It must also show, in the picture of the inside of a part,
  the related parts that are outside it.
- **From [ticket 08](/wayfinder/tickets/08-what-does-impact-mean.md).**
  The prototype must show these marks together and stay readable, also for
  a reader who does not see colours well: the selected part; "used by" and
  "uses" (D47); direct and indirect (D49); new, changed and removed (D38);
  "may be affected" (D51); solid lines for exact relations and dashed lines
  for approximate relations (D48); and the sentence that says what the map
  did not look for (D46).
- **From [ticket 09](/wayfinder/tickets/09-who-writes-what-each-part-does.md).**
  The box shows the first sentence of the description, and the card shows
  the full text (D52). The prototype also shows the state "no description
  in the code", the age of a description on the card, and the mark
  "description not updated" in the change view (D53).

- **From [ticket 11](/wayfinder/tickets/11-what-form-does-the-tool-take.md).**
  The interactive view is one page that contains everything: HTML, script,
  style and data (D61). There is no server process, and the page works with
  no network, so it cannot load a library from the internet. The prototype
  has this form. Check the size of the page for the hard case.

- **From [ticket 12](/wayfinder/tickets/12-which-licence.md).**
  A library inside the page must have a permissive licence. The page
  carries the licence notice of ikarita and of each library, as comment
  lines that the tool writes (D64).

- **From [ticket 10](/wayfinder/tickets/10-how-is-freshness-enforced.md).**
  The markdown pages are in `docs/ikarita/`, one file for each part, with
  one item on each line in a fixed order (D71, D72). They do not show the
  age of a description or the "last looked" marker; these are only in the
  interactive page (D69). The first page of the folder explains what the
  folder is. Show a real git diff of two versions of a page, to prove that
  a change of the architecture is easy to read as a diff (D66).

- **From [ticket 13](/wayfinder/tickets/13-how-does-a-contributor-add-a-language.md).**
  The input of the prototype can be an example repository of a reader
  (D77): a small made-up repository with Rust crates, a Go module and a
  Wrangler configuration. This repository is public, so the prototype
  must not show code, names or numbers of a private repository. The hard
  case (about 30 parts and 140 relations) needs a made-up example of that
  size.

- **From [ticket 15](/wayfinder/tickets/15-how-is-a-view-shared-with-a-team.md).**
  The position (the view, the open part and the selected part) is text in
  the address of the page, and the address changes while the reader moves
  (D81). The page has a control "copy position". The view draws the map
  data as text and shapes only; it never puts data into the page as HTML
  (D84). The same view code works in two places: in the local page, with
  the data inside, and on the share service, where the browser gets the
  data and unlocks it. Show the one line of a shared page: the commit, the
  date of the snapshot and the date when the link stops (D89).

## Blocked by

- [Which tools can draw an interactive architecture view?](/wayfinder/tickets/04-which-tools-can-draw-an-interactive-architecture-view.md)
- [Which views does v0 show?](/wayfinder/tickets/07-which-views-does-v0-show.md)
- [What does impact mean?](/wayfinder/tickets/08-what-does-impact-mean.md)

## Related

- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
