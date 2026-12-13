---
type: Ticket
title: "What does the map look like?"
description: "What does a developer see when they open the map of a real repository, with a change and its impact highlighted?"
x-wayfinder-type: prototype
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["04", "07", "08"]
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-13T00:13:14+09:00" }
verified: { by: "human:adusingi", at: "2026-12-13T10:29:16+09:00" }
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

## Answer

Resolved 2026-12-12. The owner decided, on the advice of the lead agent as
CTO, after several rounds of a prototype that the owner opened and used.

**ikarita draws the map itself, with no outside library. The reader always
sees where they are: a tree of parts, a path, and the open part on top of
the parts inside it. The page has the colours of the owner's palette.**

```text
┌─────────┬───────┬──────────────────────────┬─────────────────────────┬───────────────┬─────────────┐
│ ikarita │ Parts │ repository › part › part │ Structure Change Impact │ Copy position │ ink / paper │
├─────────┴───────┼──────────────────────────┴─────────────────────────┴──┬────────────┴─────────────┤
│ the tree of     │  the map of one level                                 │ the card of the selected │
│ parts           │  ┌──────────────────────────────────────┐             │ part, over the map       │
│                 │  │ the open part                        │             │                          │
│  repository     │  │                                      │             │  what it does            │
│   part          │  │   part ───► part        part         │             │  entry points and pages  │
│   part (open)   │  │     │                     │          │             │  uses / used by          │
│    part         │  │     ▼                     ▼          │             │  link to the code        │
│    part         │  │   part                  part         │             │                          │
│   part          │  └──────┼─────────────────────┼─────────┘             │                          │
│   data store    │         ▼                     ▼                       │                          │
│                 │   outside part           data store                   │                          │
├─────────────────┴───────────────────────────────────────────────────────┴──────────────────────────┤
│ the facts of the level · what the map did not look for · Legend · zoom                             │
└────────────────────────────────────────────────────────────────────────────────────────────────────┘
```

| # | Decision |
| --- | --- |
| D91 | The interactive page is **drawn by ikarita itself**: shapes (SVG), text and style, with a small script and no outside library. The tool calculates the place of each part and the route of each line. The script in the page only shows them and answers the reader. If a library becomes necessary, it is a library of ikarita. This completes D26. |
| D92 | **The parts of a level are in rows, and the same map always gives the same picture.** A part is above the parts that it uses. The data stores are in the last row. The related outside parts are above and below the level. A removed part has a place of its own after the other parts, so no other part moves (D38). The lines go through the space between the boxes. |
| D93 | **One form of line: the quiet line.** A relation is a thin line with an arrow head at the used part. It has the accent colour of the ground: the green `#22c55e` on ink. A line at rest has a lower strength, about 55 %. The lines of the part under the pointer and of the selected part have the full strength. The reader does not choose between forms of lines. |
| D94 | **The reader always sees where they are.** A tree of all parts is at the left. A path at the top names the open part and the parts that contain it, and each name is a link. There is no "Back" button; the Escape key goes up one level. The map and the tree mark each other: the pointer on a box marks its row, and the pointer on a row marks its box and its lines. |
| D95 | **The open part stays visible on top of its level**, as the parent of the parts inside it. A frame goes around the parts of the level, and the box of the open part is at the top left of the frame, with the same content as on the level above. The related outside parts are outside the frame. |
| D96 | **The card lies over the right side of the map** when a part is selected (D43). The parts do not move when the card opens or closes. |
| D97 | **The page has two grounds: ink and paper.** The colours come from the palette of the owner. Ink is dark, with the Tokyo Night colours, and it is the default. Paper is light. A ground changes the colours only. The browser keeps the choice of the reader. |
| D98 | **The look of the page:** square corners, thin borders, no shadows and no gradients for the bars, the buttons, the tree and the card; a monospace font for the interface. The shape of a box says the kind of the part (D29). The page names the font Inconsolata and uses the monospace font of the computer when that font is not installed. No font file is inside the page. |
| D99 | **A mark is never a colour only.** Each mark has a colour, a sign and a word: new (green), changed (amber), removed (red, dashed border), may be affected (purple, dotted border), used by (teal) and uses (pink). A new line and a removed line carry their sign. The change view starts with the number of parts for each mark. |
| D100 | In the committed map, **the page of a level always has the list of its parts by row, and it has the Mermaid picture only when the level is small.** The spec gives the limit. The small picture of the neighbours of each part (D40) stays. |
| D101 | **Each page of `docs/ikarita/` starts with a small header** in the Open Knowledge Format: `type`, `title` and `description`. It has no date, because the committed map depends only on the code (D69). The first page of the folder is `README.md`. |

**What the prototype is.** A small program made the pages from two
made-up repositories (D77): "example-shop", with 10 parts on level 1, and
"example-fleet", the hard case, with 31 parts and 140 relations on level 1
and 154 parts in all. No name, text or number comes from a real
repository. The prototype is on the local branch `research/map-prototype`,
at commit `1d64805`, with the local tag `map-prototype-accepted`. That
branch is not in the public repository and is never merged. The prototype
is not the product: the product calculates the picture in Rust. **The
owner keeps the prototype to compare it with the product.**

**What the prototype showed:**

| Subject | Result |
| --- | --- |
| The three views (D38) | One level, three views, each part in the same place. The position is in the address, and "Copy position" gives it (D81). |
| The hard case | The level of 31 parts and 140 relations fits in a window of 1440 by 900 at 77 %, with the tree open. The boxes and the marks are clear. The text of a box is small at that size, and the lines are dense between the rows. |
| The page as one file (D61) | 111 KB for the small repository and 293 KB for the hard one, with everything inside and no network. |
| The shared page (D83, D89) | 122 KB. The data is locked in the page and the browser unlocks it with the key after `#`. Without the key, or with a wrong key, the page says so. The line of a shared page is shown. |
| The marks (ticket 08) | All marks together stay readable on both grounds. Each text has a contrast of 4.5 to 1 or more. |
| The committed map (D66, D71) | One page for each part, one item on each line. One change of the small repository (one new part, one removed part, changed parts) gives a git diff of 469 lines in 13 files that a person can read. |
| A Mermaid picture of the hard level | It is 6195 points wide. In a local preview at the width of a GitHub page it is too small to read; it was not tested on GitHub itself. This is the reason for D100. The picture of a small level, of the neighbours of a part and of the inside of a part read well. |
| The automatic check | 130 combinations of level and view in each run: no script error, no box over another box, no text cut. It passed on ink and on paper at 1440 by 900, and on ink at 1280 by 800. |

**Reasons:**

- **Our own drawing.** The page works with no network (D61) and each
  library in it must have a permissive licence (D64). The picture needs
  rules that no general library has: the same place in three views (D38),
  the open part with its outside parts, and the same picture for the same
  map. The tool is the one place that knows the map, so it calculates the
  places. The script in the page stays small, and the same view code
  serves the share service (D84).
- **Rows.** A reader learns one rule: a part is above what it uses. The
  data stores are always at the bottom. A fixed rule gives a stable
  picture from one commit to the next.
- **One form of line.** Two other forms were built: lines that show only
  for the selected part, and one thick line for a set of lines. The owner
  chose the quiet line and removed the others. One form is less to learn
  and less to maintain.
- **Tree, path and the frame of the open part.** In the first rounds the owner
  did not see the path after they opened a part. A reader who opens a part
  must not lose the place. The tree shows the whole repository, the path
  shows the way up, and the open part on top says which part the level
  belongs to. The frame shows which parts are inside and which are
  outside, and it adds no lines. A "Back" button repeats the path, so the owner removed it.
- **The card over the map.** When the card pushes the map, each part
  moves. That breaks the rule of the same place.
- **Two grounds and one look.** The colours and the look are the identity
  of the owner. One set of colour names serves both grounds, so a ground
  cannot change the layout.
- **No font file in the page.** The font file adds about 130 KB to each
  page. The page is correct with the monospace font of the computer.
- **A mark with a sign and a word.** A reader who does not see colours
  well reads the same map (ticket 08). The lines are green on ink and the
  mark "new" is also a green, so a new line needs its sign.
- **The list by row in the committed map.** GitHub draws only Mermaid
  (D26), and Mermaid cannot draw a large level in the width of a page. A
  list by row always reads well and gives a clean diff.
- **A small header and no date.** The header makes each page a document
  that an agent and a person can read in the same way. A date would change
  at each run and break the check (D69).

**The costs that the owner accepted:**

- ikarita owns the code that places the parts and routes the lines. No
  library does this work.
- On a level of about 30 parts, the text of a box is small until the
  reader zooms.
- The page shows the font of the computer when the font of the identity
  is not installed.

**Named as later, not decided:**

| Thing | Note |
| --- | --- |
| The exact strength of a line at rest (D93) | About 55 %. 140 green lines at full strength took more of the eye than the boxes. The spec gives the value. |
| The exact colour of each mark | The spec gives the names of the colours of both grounds. |
| The limit for the Mermaid picture of a level (D100) | A number of parts or of relations. The spec decides. |
| A search in the tree | The tree of the hard case has 154 rows. |
| The font file inside the page | Possible later, if the look without it is not acceptable. |
| The words of the marks "used by" and "uses" | They can be clearer. |
| The mark "may be affected" in the tree | The tree shows new, changed and removed only. |
| A narrow window | At 1280 by 800 the card can cover parts, and the line of facts is cut. |

**Added on 2026-12-13, after one more round of the prototype.** The owner
used the prototype and asked for three more things.

| # | Decision |
| --- | --- |
| D102 | **The card can become large.** A button in the top-right corner of the card makes the card cover the stage, which is the area of the map. The tree stays. The content is in the centre, at most 1440 points wide, in two columns. The same button, or the Escape key, makes the card small again. While the card is large, a click on a related part or on a row of the tree shows that part in the large card. The size of the card is not part of the position (D81). |
| D103 | **Each page has the same three areas:** the bar at the top, the aside at the left for the navigation of that page, and the stage for the content. The name "ikarita" is always at the left end of the bar, and the switch of the ground is always at the right end. Only the middle of the bar and the content of the aside and of the stage change from page to page. |
| D104 | **A click on "ikarita" goes home.** Home is level 1 of the map, in the structure view, with no part selected. |

- **The large card.** The small card is narrow. A part with many relations
  needs room to read. The large card shows the same content as the small
  card; two columns keep each line short. The size is not in the position,
  so a person who gets a link sees the map first.
- **The same three areas.** In the prototype, the name "ikarita" was in
  the bar on one page and in the aside on another page. A reader expects
  the bar at the top and the navigation at the left, at the same place on
  each page. This is a rule for each page that ikarita gives: the
  interactive page, the shared page and the pages of the share service.
- **Home.** The reader has one fixed way back to the start. The prototype
  has a start page with the list of its examples, so "ikarita" goes to
  that page there. The product has one page, so home is level 1 of the
  map.

**Consequences for the spec:**

- The spec describes the page from the picture above and from D91–D104.
  The rules of the rows and of the routes of the lines are part of the
  spec, with the example repositories as tests (D77).
- The spec gives the exact format of a page of `docs/ikarita/`: the
  header, the order of the items, the list by row and the pictures.
- This was the last open ticket of the map. The next step is the spec.

## Blocked by

- [Which tools can draw an interactive architecture view?](/wayfinder/tickets/04-which-tools-can-draw-an-interactive-architecture-view.md)
- [Which views does v0 show?](/wayfinder/tickets/07-which-views-does-v0-show.md)
- [What does impact mean?](/wayfinder/tickets/08-what-does-impact-mean.md)

## Related

- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
