---
type: Spec
title: "ikarita v0 spec — the interactive page: the tree and the path"
description: "Specifies the tree of parts in the aside and the path in the bar: the rows of the file list of GitHub, the row of a part, the reason of a folder with no box, the order, the indent, the chevron, the looks, the click, the double click, the keys, the mark between the tree and the map, the button Parts, and each item of the path."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-29T19:33:00+09:00" }
---

This file specifies the two controls that show the reader where they are
(D94): the list "Parts" at the left, in the aside, and the path at the
top, in the bar. The marks in the tree are in
[The views and the marks](/spec/12c-page-views.md). The actions "show",
"open" and "go to level 1" change the position as
[The position](/spec/12f-page-position-keys.md) says.

# The list "Parts"

**The list is the file list of the repository, as GitHub shows it** (D750),
with the parts of the map on their rows. A person finds each folder of
their repository at its place, and sees why a folder has no box (33a). It
has the role `tree` and the label `Parts of the repository`.

The core makes the rows (`tree_rows` in `ikarita-core`) and the snapshot
holds them ([Sharing](/spec/14a-sharing.md), "The list Parts"). `treeModel`
in `js/treerows.js` reads them for one view; it has no DOM code. The
levels, the boxes, the path and the position do not change.

## The rows

- The first row is the repository: its name, 600, with an icon of 14 ×
  14 px with a 2 px border `--text`. It has no chevron. It is the row of
  level 1.
- Then each folder and each file that git tracks, or that is new and not
  ignored, also the hidden ones (`.github/`, `.gitignore`). Only `.git` is
  not in the list. ikarita shows the name of a hidden file; it never opens
  a file such as `.env` for the list (D750).
- **The order** is the one of the page of GitHub (D750): the folders first,
  then the files, each group by the bytes of the name. A folder counts with
  its final `/`, as git sorts it: `rustdoc-js/` is before `rustdoc/`. So a
  dot is first, then the digits, the capitals and the small letters:
  `README.md` is before `composer.json`.
- **A folder whose only content is one folder** is one row with it, as on
  GitHub: `.github/workflows/`. When more than one folder of the row has a
  part, each name in the row is its part: a click on `plugins/` or on
  `Fines/` in `plugins/Fines/` shows that part, and the keyboard takes the
  last one (D753).
- A folder that holds only code of a third party (`vendor/`) is one row
  that does not open. A submodule, or another repository inside this one,
  is one row too.
- Below the tree, under the row `Outside the folder`: each database,
  outside service and job, by name in byte order. They are not on the disk.
  A content folder is on the disk, so it has the row of its folder.
- Each row: 24 px high, padding 0 6 px 0 (8 + 13 × depth) px, where the
  depth of the row of the repository is 0. 12.5px, `--soft`. In one line,
  with a gap of 5 px: the chevron, the icon, the name, the words, the mark.
- The chevron: 12 px wide, `›`, 14px, `--quiet`, turned 90° when the row is
  expanded (0.12 s; no motion when the browser asks for reduced motion).
  Under the pointer: background `--panel-3`, text `--text`. A row with no
  row under it has an empty space in place of the chevron.
- The icon, 14 × 11 px, 1.1 px `--quiet`, not filled: the outline of a
  folder with a tab and a line under the tab, or the outline of a page
  with a cut corner for a file. A row under a file or a folder, and a row
  below `Outside the folder`, has the icon of its role, filled `--box`,
  with a 1.1 px border `--muted`: the shapes of
  [The map of a level](/spec/12b-page-map.md), small.
- The name: one line, cut with `…`. The name of a folder has a final `/`
  in `--quiet`. A row with no box at it or below it has its name in
  `--quiet`.
- The tooltip: the path from the root, then ` · ` and the part or the
  reason, for example `src/ · crate shelf`.
- The list has no search: a search is after v0 (D107).

## The row of a part

A part stands on the row of its own folder or file. A part that has none is
a row under it, as the outline of a file in an editor (D753). So the tree
is the tree of the disk, and no part is lost.

| Part | Its row |
| --- | --- |
| a part with a folder of its own on the disk (an App, a Go package, a folder part, a content folder) | this folder |
| a Rust module with the root file `mod.rs` | the folder of this file |
| each other part with a file (a module, a class, a binary) | its file |
| a Rust module that is written inside a file | a row under the file |
| the Go package of the folder of its Go module (label `.`) | a row under this folder |
| two Apps in one folder (a crate and a Go module) | two rows under this folder |
| the only App of the root folder | the row of the repository |
| a crate of the root folder with modules and its code in `src/` | the folder `src/` (D167): a click on the row of the repository goes to level 1 |
| a database, an outside service, a job | a row below `Outside the folder` |

- **The words of a part.** When the name of a part is not the name of its
  row, the row shows it in grey after the name: `core/ ikarita-core`. A row
  under a file or a folder shows its kind word: `. Go package`.
- A removed part has a row only in the change view, at its place.

## The reasons

A row with no part shows its reason in a few words, 11px, `--quiet`, after
the name: a folder always, a file under the pointer or with the focus
(D754, D755). The reason of a file is the first of these:

1. a file of the committed map: `the map` (D915);
2. what the reader says (`Facts.left`, [03a](/spec/03a-reader-boundary.md)):
   `test code`, `benchmarks`, `examples`, `stories`, `scripts` (in `bin/`:
   `command line`; in `migrations/` or `migrate/`: `migrations`),
   `one-time helpers`, `settings` (in a folder of languages:
   `translations`; in `routes/`: `routes`), `generated code`, `built files`,
   `types`, `minified code`, `packaging`, `third-party code`;
3. the part that has the file, when it is not an App and the file is no
   document and no template: `part of module routes`. A root package (a part
   with the folder of its App) has only the files directly in this folder: for
   a file in a folder below, the next rules decide (D870);
4. the name of a known folder: `vendor`, `node_modules`, `third_party`;
   `test`, `tests`, `testdata`, `__tests__`, `fixtures`, `e2e`; `benches`,
   `benchmarks`; `example`, `examples`; `bin`, `script`, `scripts`;
5. what the file is by its name: `CI`, `settings of git`, `settings`,
   `documents`, `images`, `fonts`, `sound and video`, `styles`,
   `translations`, `HTML of the app` (a template that gives HTML; a `.tmpl`
   is one when a request shows a page of its folder),
   `templates` (each other template), `web pages`, `SQL`, `data files`;
6. the App that has the file: `part of crate shop-api`. When its name does
   not say what the file is, it counts for a folder only when no other file
   says more (D870);
7. the language that no reader reads: `Zig, not read`;
8. `code in no part` for a language that a reader reads, else
   `not read by ikarita`. A hidden file with none of these has no reason.

**`.github/` with a workflow says `CI`** (D772): most people look there for the
checks. With no workflow it has the reason of its files.

**A reason never repeats the name of its row** (D758): `templates/` does not
say `templates`. The test takes the name in lowercase, in the singular and
with no extension; a chain of folders in one row has all its names. Then the
reason is another word with the same meaning: `migrations`:
`changes of the database`; `routes`: `URLs of the app`; `translations`:
`texts in each language`; `examples`: `not part of the app`; `benchmarks`:
`speed tests`; `scripts`: `helper programs`; `stories`:
`examples of components`; `types`: `type definitions`. For each other word
(`images/`, `style.css`) the row shows no reason.

A link is `a link`, a submodule is `another repository`.

**A folder** with a part at it or below it has no reason. Else its reason is
the one of most of its files, and a second one when the first has less than
half of them (`documents, images`). A folder with no file, or only with
`.gitkeep`, `.keep` or `.gitignore`, is `empty`, and shows this file. The list never guesses:
what no rule knows says that ikarita does not read it.

## A very large repository

The list has at most 5 000 rows of files with no part (D752). Above it, the
deepest folders show the number of their files in place of the rows
(`test code, 24 files not listed`), of two folders at the same depth the one with
the most files first. All folders stay, and so do the files of the root folder, the
files with a part and the files with a change.

An example, at the start:

```text
shelf
├── › .github/workflows/  CI
├── ⌄ crates/
│   ├── › card-payments/
│   └── › mail-links/
├── › src/  shelf
├── › tests/  test code
├── .gitignore
├── Cargo.toml
└── README.md
OUTSIDE THE FOLDER
└── shelf-db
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

- At the start, the row of the repository, the row `Outside the folder`
  and each folder with no part that has an App below it are expanded
  (D756), so that the reader sees each crate, package and Go module with no
  click. Each other row is not expanded. A folder that had an App which is
  removed now is expanded too, in each view: the folder does not close or
  open when the reader changes the view.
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
| a click on a folder row that is a folder box of the map | shows the box, as the row of a part (D255) |
| a click on the row of a folder with a quiet box | expands it and selects the quiet box, with its card; when it is selected and expanded, closes it (D759, D778) |
| a click on another row with rows below it | expands or closes it; it changes no position (D167) |
| a click on a file with no part | gives it the focus, which shows its reason, and opens its text over the map; it changes no position (D755, D810, [34a](/spec/34a-read-files.md)). On a page with no server the row is a link to the file on GitHub, with the sign `↗` (D1111); with no address there, the page says how to read it |
| a click on a folder that does not open, or on a removed file | gives it the focus, which shows its reason; it changes no position (D755) |
| a double click on the row of a part with parts inside | opens the part, and goes through a folder that is alone (D243, [The map of a level](/spec/12b-page-map.md)) |
| a double click on another folder row | expands or closes it one time: the second click does nothing |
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
  (true for the selected part; false for each other row), and
  `aria-current="location"` for the open part. Right, Left, Up, Down,
  Home and End work on a folder row as on the row of a part.
- The first click of a double click draws the rows again, so the browser
  sends no `dblclick`: the page takes the second click (`detail` 2) as
  the double click. Both clicks must be on the same row (D1132): the system
  can count two fast clicks near the border of two rows as one double click,
  and then each row gets its own click.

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
`shown` or `hidden`. With no value the tree shows, but not in a window of
760 px or less: there it covered two thirds of the picture, and a person
opens it with `Parts`. With another value the tree shows. When
`localStorage` cannot be used, the page starts as with no value, and the
choice is not kept. The choice is not part of the position (D81). The button has
`aria-controls` = the aside and `aria-pressed` = true when the tree shows.

# The path

The path is in the bar, after the button `Parts` (D94). It names the open
part and the parts that contain it, and each name is a link to its level.
There is no "Back" button: the Escape key goes up one level (D94; see
[The keys](/spec/12f-page-position-keys.md)). It has the role
`navigation` and the label `Path`. It takes the free width of the bar.

- When the App in the root folder is the first picture, its picture is
  the one of the repository (07b, "One picture for the App in the root
  folder"): the App is one item with the name of the repository, and it
  is the item of the open part when that App is open (D1085).
- Each other repository has two pictures or more: its item says so with
  the kind word `repository` before the name. At level 1 it is the only
  item, with the look of the open part. Its tooltip is
  `Go to the top of the repository`. In a window of at most 760 px, the
  items have no kind word: the names need the room.
- When a part is open, the items are: the name of the repository, then
  for each part of the chain from level 1 down to the open part, the sign
  `›` and the part. The last item is the open part.
- An App in the root folder that is not the first picture is an item of
  its own with its kind word, also when its label is the name of the
  repository (D427, D436): `repository shop › Rails app shop › app`.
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
| D94 | The list "Parts"; The mark between the tree and the map; The path |
| D167 | The row of a part; A click, a double click and the keys |
| D750 | The rows |
| D752 | A very large repository |
| D753 | The row of a part |
| D754 | The reasons |
| D758 | The reasons (no reason repeats the name) |
| D759, D778 | A click, a double click and the keys |
| D772 | The reasons (`CI`) |
| D870 | The reasons (a root package) |
| D874 | The words of a quiet box in the picture |
| D755 | The reasons; A click, a double click and the keys |
| D1111, D1132 | A click, a double click and the keys |
| D756 | Expanded rows |
| D429 | The row of a part (the root folder); The path |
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
