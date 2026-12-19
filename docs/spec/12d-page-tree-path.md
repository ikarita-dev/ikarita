---
type: Spec
title: "ikarita v0 spec — the interactive page: the tree and the path"
description: "Specifies the tree of parts in the aside and the path in the bar: the rows, the folder rows, the order, the indent, the chevron, the looks, the click, the double click, the keys, the mark between the tree and the map, the button Parts, and each item of the path."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-19T17:38:28+09:00" }
---

This file specifies the two controls that show the reader where they are
(D94): the tree of all parts at the left, in the aside, and the path at the
top, in the bar. The marks in the tree are in
[The views and the marks](/spec/12c-page-views.md). The actions "show",
"open" and "go to level 1" change the position as
[The position](/spec/12f-page-position-keys.md) says.

# The tree

**From `0.1.0-alpha.6`** a folder row whose folder is a folder box of the map (the same name `dir:<path>`) acts as the row of a part ([The folder map: the layout](/spec/20b-folder-pictures.md), "The tree", D255). The path in the bar names the folders too, and the boxes of the path are also at the top of each picture (D257).

The tree is a list of all parts of the repository, at the left of the
page. A part is under the part that contains it, and the parts of level 1
are under the folders of the repository that hold them, so that a reader
sees the folders of their own project (D94, D167). It has the role `tree`
and the label `Parts of the repository`.

The tree takes the folders only from the paths that the map data already
has (`code.path` of each part); the map data, the boxes, the levels, the
path and the position do not change (D167). `treeModel` in
`js/treerows.js` makes the rows from the parts of one view; it has no DOM
code.

## The folder of a part

The rules use the role and the stable name, not the kind (D204):

- An app or a part inside an app whose stable name names the folder of its code
  (`<kind>:<folder>`, 02d) has that folder: today a Go module (the folder of
  its `go.mod`) and a Go package (the folder of its file).
- Another app, today a crate: the folder above the last folder `src` of the path of its root
  file (`crates/mail-links/src/lib.rs` gives `crates/mail-links`), else
  the folder of its root file (a root file at another path, 04a). The map
  data has no folder of the `Cargo.toml`, so this is the rule.
- A Rails app: the folder above `config` of its root file
  `config/application.rb` (D429).
- Another part inside an app, today a module, has no folder: it is under the
  row of its parent.
- A data store, an outside service and a job have no folder: each is it under the row of the repository.

## The rows

- The first row is the repository: its name, 600, with an icon of 14 ×
  14 px with a 2 px border `--text`. It has no chevron. It is the row of
  level 1.
- **The part of the root folder.** When exactly one crate, Go module or
  other App of level 1 has its folder in the root folder of the
  repository, it has no row of its own: it is one row with the repository
  (D167, D429).
  - A crate of the root folder with modules: its modules are under a
    **source folder row**, the first folder of the path of its root file
    (`src/` for `src/lib.rs`). This row is the row of that crate: its key
    is the stable name of the crate, and it takes the marks of the crate
    (open, selected, under the pointer, the change mark, the impact mark).
    Only this crate gets a source folder row; the modules of a crate in a
    folder stay directly under its row.
  - A crate of the root folder with no module, or with its root file in
    the root folder, has no source folder row. Its modules (if any) are
    directly under the row of the repository.
  - A Go module of the root folder: its Go packages are under the row of
    the repository, in their folders (below).
  - Another App of the root folder, for example a Rails app: the parts
    inside it are under the row of the repository, in their folders; only
    a root file in `src/` gives a source folder row (D429).
  - In these cases, the row of the repository shows the mark of that
    part, and the look of the open part also when that part is open.
  - When two parts of level 1 are in the root folder (a crate and a Go
    module), each keeps its own row under the repository, and the Go
    packages of that Go module are one list under it, with their labels.
- **Folder rows.** A part of level 1 whose folder is not the root folder
  is under a row for each folder above it that no part owns
  (`crates/mail-links` is under `crates/`). The Go packages of a Go module
  follow the folders inside the Go module in the same way; a folder that
  is itself a Go package is that one row, and the packages inside it are
  under it. The Go package of the folder of its Go module (label `.`) is
  directly under the row of the Go module.
- A folder row whose only row inside is another folder row is one row
  with it: `internal/plan/`.
- A folder row: the chevron, a folder icon, and the name of the folder
  with a final `/` in `--quiet`. The folder icon is 14 × 11 px, the
  outline of a folder with a tab and a line under the tab, not filled,
  1.1 px `--quiet`: it is not the shape of a part. Its tooltip is
  `folder <path>/`, for example `folder crates/`. The source folder row
  has the same look; its tooltip is `crate <label>: its code is in
  <folder>/`.
- The name of a part under a folder row does not repeat the folder: a Go
  module with the label `tools/sync` under the row `tools/` shows `sync`,
  a Go package `internal/api/v2` under the row `internal/api` shows `v2`.
  The tooltip keeps the full label. A crate shows its package name.
- Under the row of a part, the parts whose parent is that part, and the
  parts of level 1 whose folder is inside its folder.
- **The order under one row:** first the rows that have rows inside
  (folder rows and parts together), then the rows with nothing inside,
  each group by name in byte order, then by key; then the parts that are not code (data
  stores, outside services, jobs), by name in byte order (D167). "Rows inside" counts the rows of the view.
- A removed part (in the map of the compared point only) has a row only
  in the change view, in its folder
  ([The core: the change](/spec/07c-core-change.md) gives the removed
  parts and their parents). A click on the row of a removed part whose
  parent is also removed shows the level of now that contains its
  highest removed ancestor, with that ancestor selected.
- Each row: 24 px high, padding 0 6 px 0 (8 + 13 × depth) px, where the
  depth of the row of the repository is 0, the rows under it have depth
  1, and so on. 12.5px, `--soft`. In one line, with a gap of 5 px: the
  chevron, the icon, the name, the mark.
- The chevron: 12 px wide, `›`, 14px, `--quiet`, turned 90° when the row is
  expanded (0.12 s; no motion when the browser asks for reduced motion).
  Under the pointer: background `--panel-3`, text `--text`. A row with no
  row under it has an empty space in place of the chevron.
- The icon of the role: a small shape of 14 × 11 px, filled `--box`, with
  a 1.1 px border `--muted`: a crate has round corners of 3.2; a module
  of 0.6; a Go module has its corners cut by 3; a Go package has a
  folded corner of 4; a data store is a cylinder with a rim of 2.4; an outside service leans by
  4; a job has a point of 4.5 at its right side. These
  are the shapes of [The map of a level](/spec/12b-page-map.md), small.
- The name: one line, cut with `…`. The tooltip of a part is the kind
  word and the label, for example `module routes`; for an outside service and
  a job, then `, outside service` or `, job`.
- The mark, at the right end (see [The views](/spec/12c-page-views.md)).
- The tree has no search: a search in the tree is after v0 (D107).

An example: a repository with a crate in its root folder (code in `src/`)
and two crates in `crates/`, at the start:

```text
shelf
├── crates/
│   ├── card-payments
│   └── mail-links
└── src/
    ├── › accounts
    └── config
```

## The looks of a row

| Row | Look |
| --- | --- |
| the open part (or the repository at level 1) | background `color-mix(in srgb, --text 6%, transparent)`, text `--text`, name in 700, and a bar of 3 px in `--text` at the left, 2 px from the top and the bottom |
| the selected part | background `color-mix(in srgb, --text 15%, transparent)`, text `--text` |
| under the pointer, or marked from the map | a 1 px line `--soft` inside the row, text `--text` |
| a part whose row is hidden (a row above it is not expanded): its nearest row that shows, also a folder row | a 1 px dashed line `--line-bright` inside the row |
| the focus of the keyboard | a 2 px line `--text` inside the row |

## Expanded rows

- At the start, the row of the repository is expanded, and each folder
  row that is not inside a part and has a part of level 1 below it (D167),
  so that the reader sees all crates and Go modules with no click.
- The source folder row of the root crate, and the folder rows of the Go
  packages of a Go module of the root folder, are expanded at the start
  when level 1 has at most 5 code parts (`FEW_PARTS`). Each other row is
  not expanded: the modules stay closed.
- When the open part or the selected part changes (by any action), each
  row above the open part and above the selected part is expanded, also
  the folder rows, and the row of the selected part (else of the open
  part, else the repository) scrolls into the aside when it is not
  visible. Only the aside scrolls, by the smallest amount: never the page
  or a page around a frame (no `scrollIntoView`, which scrolls each
  container and each frame above the row) (D169).
- A click on the chevron expands or closes that row in the tree only. It
  changes no position.
- The expanded rows are not part of the position and the browser does not
  keep them.

## A click, a double click and the keys

| Action on a row | Result |
| --- | --- |
| a click on the row of a part | shows the part: the page shows the level that the part is on, with the part selected; when the part is the open part, it selects it |
| a click on the row of the repository | goes to level 1, with no part selected and no automatic open (D109) |
| a click on a folder row | expands or closes it; it changes no position (D167) |
| a click on the source folder row of the root crate | shows the crate, as a click on the row of a crate (D167) |
| a double click on the row of a part with parts inside (also the source folder row) | opens the part, and goes through a folder that is alone (D243, [The map of a level](/spec/12b-page-map.md)) |
| a double click on a folder row | expands or closes it one time: the second click does nothing |
| Enter | the row of a part with parts inside: opens it; else the same as a click |
| Down, Up | the focus goes to the next or the previous row that shows |
| Home, End | the focus goes to the first or the last row that shows |
| Right | expands the row; on an expanded row, the focus goes to its first row below |
| Left | closes an expanded row; else the focus goes to the row of its parent |

- While the card is large, a click on a row shows the part in the large
  card (D102; see [The card](/spec/12e-page-card.md)).
- The tree has one Tab stop: the row with the focus has `tabindex="0"`,
  each other row `-1`. The focus starts on the row of the selected part,
  else of the open part, else the repository. When the position changes
  while the focus is not in the tree, the Tab stop goes to that row again.
- "A part with parts inside" is a part whose box would have the button
  `<n> inside ›` in the view ([The map of a level](/spec/12b-page-map.md)):
  so in the change view also a part whose level is only in the compared
  map.
- The row of the repository has no chevron and stays expanded: Left does
  nothing on it, Enter and a click go to level 1, and a double click does
  nothing.
- Each row, also a folder row, has the role `treeitem`, `aria-level` (its
  depth + 1), `aria-expanded` when it has rows below it, `aria-selected`
  (true for the selected part; false for a folder row), and
  `aria-current="location"` for the open part. Right, Left, Up, Down,
  Home and End work on a folder row as on the row of a part.
- The first click of a double click draws the rows again, so the browser
  sends no `dblclick`: the page takes the second click (`detail` 2) as
  the double click.

## The mark between the tree and the map

The map and the tree mark each other (D94). These marks change no
position.

- The pointer on a box, or the focus of the keyboard on a box: the row of
  that part takes the look "under the pointer". When the row is hidden, its
  nearest row that shows takes the dashed look. No row expands and the
  tree does not scroll.
- The pointer on a row, or the focus of the keyboard on a row: when the
  part has a box on the level, that box and its lines take their look
  "under the pointer" ([The map of a level](/spec/12b-page-map.md)).
  Else nothing changes on the map.
- When the page draws again, the part under the pointer keeps these looks.

## The button "Parts"

The button `Parts` in the bar hides or shows the aside with the tree. The
stage then takes the free width, and the picture fits again
([The map of a level](/spec/12b-page-map.md)). The browser keeps the
choice in `localStorage`, under the key `ikarita.tree`, with the value
`shown` or `hidden`. With no value, or with another value, the tree shows.
When `localStorage` cannot be used, the tree shows and the choice is not
kept. The choice is not part of the position (D81). The button has
`aria-controls` = the aside and `aria-pressed` = true when the tree shows.

# The path

The path is in the bar, after the button `Parts` (D94). It names the open
part and the parts that contain it, and each name is a link to its level.
There is no "Back" button: the Escape key goes up one level (D94; see
[The keys](/spec/12f-page-position-keys.md)). It has the role
`navigation` and the label `Path`. It takes the free width of the bar.

- At level 1, the path is one text, not a link: the name of the
  repository, 500 13px, `--quiet`, padding 4 px 2 px. Its tooltip is
  `The top of the repository`.
- When a part is open, the items are: the name of the repository, then
  for each part of the chain from level 1 down to the open part, the sign
  `›` and the part. The last item is the open part.
- An App with the stable name key `.` whose label is the name of the
  repository (D427) is one item with the repository (D429): the path is
  `shop › app`, not `shop › shop › app`. When that App is
  open, the item of the repository is the item of the open part. This
  holds only when that App is the only App with the key `.`; beside
  another one (a Go module in the root folder), it is an item of its own
  with its kind word: `shop › Rails app shop › app` (D436).
- An item of the path is a button: a 1 px border `--line-bright`,
  background `--panel`, padding 3 px 8 px, 600 12.5px, `--soft`, one line.
  A part item has the kind word first (600 9.5px, capitals, letter spacing
  0.03em, `--quiet`), a space, then its label. Under the pointer:
  background `--panel-3`, border `--quiet`, text `--text`, underline.
- The item of the open part: background `--text`, border `--text`, text
  `--bg` (its kind word `color-mix(in srgb, --bg 72%, --text)`),
  `aria-current="location"`, no underline, the normal pointer. When a new
  level comes in, it flashes once: an outline of 2 px `--soft` at 2 px
  that moves out to 6 px and fades in 450 ms (none with reduced motion).
- The sign `›` between two items: 15px, `--quiet`, hidden from assistive
  technology.
- When the path is too long, each item except the item of the open part
  becomes narrower and is cut with `…`. The item of the open part is never
  cut.

| Click on | Result | Tooltip |
| --- | --- | --- |
| the name of the repository | goes to level 1, with no part selected and no automatic open (D109) | `Go to the top of the repository` |
| a part above the open part | opens exactly that part, also when its only content is a folder (D243), with no part selected | `Go to <label>` |
| the open part | keeps the level and removes the selection | none |

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D41 | The path |
| D81 | Expanded rows; The mark between the tree and the map; The button "Parts" |
| D94 | The tree; The mark between the tree and the map; The path |
| D167 | The tree; The folder of a part; The rows; Expanded rows; A click, a double click and the keys |
| D429 | The folder of a part; The rows (the part of the root folder); The path |
| D169 | Expanded rows (only the aside scrolls) |
| D102 | A click, a double click and the keys |
| D107 | The rows (no search) |
| D109 | A click, a double click and the keys; The path |

# Related

- [The interactive page](/spec/12a-interactive-page.md)
- [The map of a level](/spec/12b-page-map.md)
- [The views and the marks](/spec/12c-page-views.md)
- [The card](/spec/12e-page-card.md)
- [The position and the keys](/spec/12f-page-position-keys.md)
- [The core: levels](/spec/07b-core-levels.md)
- [The core: the change](/spec/07c-core-change.md)
