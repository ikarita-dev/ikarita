---
type: Spec
title: "ikarita spec — the folder map: folders, relations and positions"
description: "Which folders of a repository become a box on the first picture, how the core makes a picture for each such folder, how the relations of the parts inside join to a folder box, the marks of the change view and the impact view on a folder, the names and the positions of folders, and what the snapshot and the committed map get. The first of two files on the folder map of 0.1.0-alpha.6."
tags: [ikarita, spec, alpha-6]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-28T04:01:00+09:00" }
---

This file is the first of two files on the folder map of `0.1.0-alpha.6`
(D210, D213). It specifies which folders are boxes, the pictures of the
folders, their lines, their marks, their names and positions, and the
data. [The folder map: the layout, the lines and the page](/spec/20b-folder-pictures.md)
(`20b`) specifies the layout of each picture, the routes of the lines and
what the page draws. Each rule of this file and of `20b` that the owner did
not decide is proposed by the lead while the owner was away; the owner has
not confirmed it (D250 to D259).

The owner decided (D210, D211, D212): the first picture shows the folders
closed, each one box with `N inside ›`; a click on a box with content opens
it as the next picture; the title is the real path (`shop › crates`); the
boxes of the path are at the top of each picture, joined by the grey line
"contains"; the map fills almost the whole window; the lines are Bezier
curves and no line passes behind a box; the word "level" is never shown.

# The architecture: a folder is one more picture of the core

A folder box is a box of the core, and a folder has a picture of the
core, as an open part has today (D252). The core makes the folders from
the paths of the map data with the rule of the tree (D167), calculates the
places and the routes of each folder picture, and puts them into the
snapshot. The page only draws them. So:

- D91 holds: the page calculates no place and no route.
- D92 holds: the same map gives the same picture, byte for byte.
- The map data does not change: format 2 stays (02c). A folder is not a
  part. It has no kind, no role and no stable name of 02d.
- The pictures inside an App do not change their boxes and lines (only
  the layout of `20b` changes), because an outside box is never a folder
  ("The boxes and the lines of a folder picture").
- The committed map does not change (see "The committed map").

The test of the architecture against the code of `0.1.0-alpha.5`: the
levels come from `Index` (the parent, the children and the chain of each
part, `crates/core/src/levels/index.rs`) and from `lines_by_level`, which
visits each relation one time with the chains of its two ends. A folder
fits in this as a node of the tree with a parent and children: the core
adds the folder nodes to the index of the page, with the parts of level 1
under them. The rule of 07b "How a relation shows on a level" then gives
the lines of each folder picture with no new code, except one rule: an end
outside a folder picture shows as its part of level 1, not as a folder
(below). The places (`08a`, `08b`) take a `LevelPicture` and do not know
what the open box is, so they need no change for folders; the changes of
`20b` are for every picture. The page draws the levels of the snapshot by
their `open`; a folder picture is one more item of `levels`. Nothing in
the code needs a layout in the page.

# Words of this file

- An **App** is a part of level 1 with the role `app` (02a). The parts of
  level 1 with another role (data, an outside service, a job) are the
  **other parts of level 1**.
- The **folder of an App** is the folder of its row in the tree
  ([The tree and the path](/spec/12d-page-tree-path.md), "The folder of a
  part", D167): the folder that its stable name gives (a Go module, a
  package of JavaScript), else the folder above the last `src` of its root
  file (a crate), else the folder of its root file. `.` is the root folder.
- A folder **holds** each folder and each file below it.
- The **first picture** is the picture of level 1: `open` is null.

# Which folders become a box

Since 0.1.0-alpha.48, the first picture shows the Apps in their folder when they
have relations ([33j](/spec/33j-repository-picture.md)). The rules below give
the folders, their own pictures, and the closed boxes of each other repository.

The core makes the folder boxes from the map data of now, in these steps
(D250):

1. **Candidates.** Each folder above the folder of an App, except the root
   folder, is a candidate, unless it is itself the folder of an App. An
   App that is in the folder of another App therefore never gets the
   folder of that App as a box: the folder is already a part.
2. **The holder.** The holder of an App is the deepest candidate that
   holds its folder and is not its folder; else the first picture. The
   holder of a candidate is the deepest candidate above it; else the
   first picture. The **items** of a candidate are the Apps and the
   candidates whose holder it is.
3. **A box needs two items.** Take the candidates from the deepest to the
   highest (by the number of `/`, then in byte order). A candidate with
   fewer than 2 items is not a box: its items go to its holder. Do this
   again until no candidate changes. So a folder with one item gives no
   useless click, and a chain of folders with one folder each becomes one
   box (`mono/apps/`), as a chain of folder rows is one row in the tree.
4. **No useless first step.** When the first picture then has exactly one
   box of an App or a folder, and this box is a folder, that folder is not
   a box: its items go to the first picture. Do this again until it is not
   true. The other parts of level 1 do not count, as for `homeOpen` (07b).
5. **The other parts of level 1** (data stores, later outside services and
   jobs) are always on the first picture. They are in no folder: a data
   store of a Wrangler file is a resource of the account, not a folder of
   code, and the prototype that the owner accepted shows them so.

The remaining candidates are the **folders** of the map. The **label** of
a folder is its path from the folder of its holder, with a final `/`:
`crates/`, `mono/apps/`. Its **name** is `dir:` and its path:
`dir:crates`, `dir:mono/apps` (see "The name of a folder").

Inside an App nothing changes (D251): the modules of a crate stay its tree
of modules, the folders and files of a package of JavaScript stay their
parts (D205, D222), and the Go packages of a Go module stay one flat list
(D31). A folder box is only between the repository and its Apps.

## The cases

| Case | Rule | Example (first picture) |
| --- | --- | --- |
| `crates/` with 2 or more crates | step 3: a box | `example-shop`: `crates/ · 6 inside` |
| `crates/` with one crate only (`crates/core`) | step 3: no box; the crate is on the first picture | a box `crate core` |
| `apps/web`, `packages/money`, `tools/report` (one item each) | step 3: no box | `js-workspace`: 3 Apps, as today |
| `tools/sync` alone in `tools/` | step 3: no box; the label of a Go module is already its path | `Go module tools/sync` |
| `mono/apps/a`, `mono/apps/b`, nothing else in `mono/` | step 3: `mono/` has one item | one box `mono/apps/` |
| `crates/a` … `crates/h`, nothing else | step 4: the first picture would be one folder | the 8 crates, as today |
| A root crate (`src/lib.rs`) and `crates/` | the folder of the root crate is `.`: never a candidate; `src/` is its own code (D167) | `crate shop-util`, `crates/` |
| A root `package.json` App and `packages/` | the same: `.` is the folder of the App; `packages/` is not owned | the App, `packages/` |
| A Go module in the root and Go packages in folders | the packages are inside the Go module, not on the first picture | one Go module (home opens it, D109) |
| A data store in `crates/app/wrangler.toml` | step 5 | on the first picture, next to `crates/` |
| No folder above any App | no candidate | the first picture of today |
| One App only | no candidate; `homeOpen` as today (07b, D109) | home opens the App |

## The first pictures of the examples and of ikarita

The numbers come from a trial script on the map data of `0.1.0-alpha.5`
(`ikarita map --json --dry-run` and the `expected/map.json` of each
example). "Before" is the number of boxes of level 1 today.

| Repository | Form | Before | First picture | Lines |
| --- | --- | --- | --- | --- |
| ikarita | root crate, `crates/` (11), `share-service/`, `xtask/`, an R2 bucket | 15 | `ikarita`, `crates/ · 11 inside`, `ikarita-share-service`, `xtask`, `ikarita-shares` | `ikarita` → `crates/` (124 relations), `ikarita-share-service` → `crates/` (8), `ikarita-share-service` → `ikarita-shares`, `xtask` → `crates/` (9); 778 relations are inside one box |
| `example-shop` | `crates/` (6), `tools/sync`, two data stores | 9 | `crates/ · 6 inside`, `Go module tools/sync`, `shop-production`, `shop-files` | `crates/` → each data store |
| `example-fleet` | `crates/` (24), `tools/` (2), five data stores | 31 | `crates/ · 24 inside`, `tools/ · 2 inside`, five data stores | `crates/` → each data store |
| `rust-workspace` | root crate, `crates/` (4) | 5 | `shop-util`, `crates/ · 4 inside` | `crates/` → `shop-util` |
| `mixed-binding-join` | `crates/` (3), `workers/` (2), two D1 databases | 7 | `crates/`, `workers/`, two D1 databases | `workers/` → `crates/`, each folder → each database |
| `js-package-names` | root program, `packages/` (3) | 4 | the program, `packages/ · 3 inside` | the program → `packages/` (3 relations) |
| `mixed-worker-website-cases` | 12 Apps in their own folders, `mono/apps/` (2) | 15 | 12 Apps and `mono/apps/ · 2 inside` | as today, and `mono/apps/` joined |
| `committed-map-names` | `crates/` (2), `tools/` (3), a root Go module, data stores | 11 | 8 boxes | none |
| `places-wide-rank` | `crates/a` … `crates/h` only | 8 | the 8 crates (step 4) | as today |
| `js-workspace` | `apps/web`, `packages/money`, `tools/report` | 3 | the 3 Apps (step 3) | as today |
| `rust-one-crate`, `go-root-module` | one App | 1 | the App; home opens it | — |

A person recognises each of these: the boxes are the folders that they see
in their editor, and the words are the words of the tree. The trial on
four private repositories of the owner (a Rust workspace with a Vite
website, a Next.js app with packages, a Go server with a Next.js website,
a Rust app with a Node.js program) gave 4, 3, 2 and 3 boxes in place of 7,
4, 2 and 4, each recognisable; its results are outside the repository.

# The boxes and the lines of a folder picture

Each folder F has a picture: its `open` is the name of F. The first
picture is the picture of the root. Its boxes and lines follow 07b, with
the folders in the tree (D252, D253):

- The **parts of the picture of F** are its items. The parts of the first
  picture are the Apps and folders that it holds, and the other parts of
  level 1.
- `top(x)` is the part of level 1 that contains a part x, or x itself.
- **box(x)** on the picture of F (or the first picture): when F holds
  `top(x)` at any depth, the item of F that holds it (the App itself, or a
  folder of F), **inside**; else `top(x)` itself, **outside**. On the first
  picture each box is inside.
- **An outside box is never a folder.** It is always a part of level 1, as
  on the picture of an App today. So the picture of each App and of each
  part inside an App is the same as today, a folder picture has real parts
  around it, and the card of an App on a folder picture names the same
  neighbours as the committed map.
- The lines follow "How a relation shows on a level" and "The lines of a
  level" of 07b: one line for each pair of boxes that a relation gives; no
  line when both ends are one box, when both ends are outside, or when an
  end is the open part. `exact` is true when one relation behind it is
  exact: a line between two folders with one Cargo dependency behind it is
  solid. `direct` is the relation of the map data with these two ends, so
  it is null when an end is a folder. `insideCount` counts the other
  relations behind.
- Bands: a folder and an App of the picture are `code`; the other parts of
  level 1 are `store`; an outside box is `uses-level` or `used-by-level`
  (07b).

**A relation inside one folder box** (both ends in the same box) gives no
line on that picture (D253). The prototype hid it; a line from a box to
itself carries no direction and no place to draw it. The card of the
folder says the number: `<n> relations between the parts inside.`
(`1 relation`), and the folder picture shows these relations as lines.

**The label of a line.** The prototype showed words on two lines
(`serves its files`, `calls /api`). A label is not in `0.1.0-alpha.6`
(D253): the title of the line and the card already say how it was found
(12b, 12e), and a label needs a place that no line and no box covers.

**The neighbours** of a part or a folder come from the picture that it is
on, with the walk of 07b, as today. The page makes them from the lines of
that picture (14a). The indirect count of an App in a folder counts only
the boxes of its picture, as for a module today (a known limit, D252).

**The picture where a part is.** A part of level 1 is on the picture of
its holder. Each other part is on the level of its parent, as today.

## Example: ikarita

The first picture has 5 boxes and 4 lines. `ikarita` → `crates/` is
solid, with `direct: null` and `insideCount: 124`: the card says
`exact: 124 relations of parts inside`. The picture of `dir:crates` has
the 11 crates of `crates/` inside, the three Apps outside (`uses-level`),
and 24 lines, for example `crate ikarita-core` → `crate ikarita-model`
(33 relations). On the picture of `crate:ikarita-core`, the outside boxes
are `crate ikarita-model` and the crates that use it, exactly as today.

# The marks of a folder

## The change view

The folders come from the map of now only (D254). The compared map gets
no folders of its own:

- A part of level 1 of the compared map (also a removed one) is on the
  picture of the folder of now that holds its folder, the deepest one;
  else on the first picture. So a part does not show as removed when a
  new sibling made a folder box around it.
- A folder that is only in the compared map is no box: its removed Apps
  are boxes of their own on the picture where the rule above puts them.
- The mark of a folder box: `new` when each part of level 1 that it holds
  is new; else `changed` when one part that it holds (at any depth, in
  now or in the compared map) is new, changed, changed inside or removed;
  else none. A folder is never `removed`. The word of `changed` on a
  folder box is `~ changed inside`.
- "May be affected" (07c) applies to a folder box as to each box: it uses
  a box with a mark.
- **Inside counts.** For each folder with a mark, the change data has the
  number of parts of level 1 that it holds, by mark: `new`, `changed`
  (changed or changed inside), `removed`. The folder box shows them
  (`20b`), so a person sees how much changed inside without a click.
- The counts of a picture (07c) count a folder box once, by its mark. A frame
  around its Apps (33j) does not count: the Apps count.

## The impact view

A folder box is a box of the picture: the walk of 07d starts from it when
it is selected, and it gets the marks "uses" and "used by" as any box.
When the open folder is selected (its box in the path, `20b`), the seeds
are its items, as for an open part. The sentence of the impact view
(12c) has the label of the folder as X: `▲ If you change crates/, 3 parts
that use it may break.` The reference walk (`expected/impact.json`, 07d)
has the folder pictures too.

# The name of a folder

A folder has a **name**: `dir:` and its path from the root, with `/`
between the names, as `folder` of 02d: `dir:crates`, `dir:mono/apps`
(D251). The tree already uses this key for a folder row (12d), so the row
and the box have one name. A reader never declares the kind `dir` (03a
checks it), so no stable name of a part starts with `dir:`. The name is
stable while the path is the same. When a folder stops being a box (one of
its two items goes), its name names nothing.

# The position and the links

The position (12f) takes the name of a folder in `open` and in `sel`
(D256):

- `open=dir:crates` shows the picture of the folder. `sel=dir:crates`
  selects its box on the picture of its holder.
- `ikarita open <position>` and `ikarita share <position>` accept the name
  of a folder of now in step 4 (10a); each other name that starts with
  `dir:` is "not a part of this map".
- **Old links still work.** A link names a part, never a folder before
  `0.1.0-alpha.6`. `open=<part>` shows the same part as before. A `sel`
  of a part of level 1 that is now in a folder, with no `open`, or with
  `open=` or `open=` a folder that holds it, shows the picture of its
  holder with the part selected, and no notice (a new rule between steps
  4 and 6 of 12f). A shared link of an older version opens in the view of
  that version (D84), which never sees a folder.
- **Back and Escape.** Escape on a picture goes to the picture that holds
  it: from an App in a folder, to that folder; from a folder, to its
  holder (a folder or the first picture, `open=` when `homeOpen` is not
  null). The history of the browser has one entry for each new picture,
  as for a level (12f).
- **Home** does not change (07b, D109): `homeOpen` comes from the map
  data. A repository with one App never has a folder box (step 4).
- **Share position** copies the position with the name of the folder.

# The data

- **The map data** does not change: format 2 (02c). No reader and no
  command output changes.
- **The snapshot** goes from 3 to 4 (14a), because its shape and meaning
  change (D251):
  - a new key `folders` after `homeOpen`: one item for each folder, sorted
    by `name`: `{ name, path, label, holder, items, relations }`, where
    `holder` is the name of the holder folder or null for the first
    picture, `items` the names of its items in byte order, and `relations`
    the number of relations between the parts inside (the card);
  - `levels` has one more item for each folder, in the order of `open`
    (null first, then byte order, so `dir:` among the stable names);
  - the first item of `levels` is the first picture with its folder boxes;
  - `change` has `folders: [{ folder, new, changed, removed }]` for each
    folder with a mark, and the box marks and counts of each folder
    picture in `levels`.
  The view of `0.1.0-alpha.6` refuses a snapshot 3, and an older view
  refuses a snapshot 4 (14e, step 5). A shared link of an older version
  keeps its own view (D84).
- **The committed map** does not change (D251). Its pages, its pictures
  and its rows keep level 1 with no folder, because the core makes them
  with the levels of the map data, as today. So no user gets a diff in
  `docs/ikarita/` from `0.1.0-alpha.6`, and `ikarita check` stays green
  after the update. The README of the committed map still shows the parts
  of the top by row: for ikarita the 15 boxes of today, in 6 rows, with
  the line `The picture is too large for this page.` Folders in the
  committed map can come later, with one diff on purpose.

# Tests

- The rule of the folders: each case of "The cases", as a unit test of
  the core on small map data; and on each example: each App is in exactly
  one place; no folder has fewer than 2 items; the first picture is never
  one folder alone; the same map gives the same folders.
- The first pictures of "The first pictures of the examples and of
  ikarita", as expected data of the examples (`expected/places.json`,
  `change.json`, `impact.json` get the folder pictures).
- The pictures inside an App: the boxes and lines of each level of an App
  are the same with and without folders (only the layout of `20b`
  changes).
- The change view: a new sibling that makes a folder box does not mark the
  old App removed; a folder with only new parts is new; the inside counts.
- The position: each rule of "The position and the links", in the core
  (`ikarita open` with a folder name) and in the page; an old link with
  `sel=crate:shop-api` shows the picture of `crates/`.
- The committed map of each example and of ikarita is the same, byte for
  byte, as with `0.1.0-alpha.5`.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D31, D41 | Which folders become a box (inside an App nothing changes) |
| D44 | The change view |
| D47, D49 | The impact view |
| D48, D50 | The boxes and the lines of a folder picture |
| D84 | The position and the links; The data |
| D91, D92 | The architecture |
| D109 | The cases; The position and the links |
| D167 | Words of this file; Which folders become a box |
| D210 to D212 | The introduction |
| D250 to D256 | Which folders become a box; The boxes and the lines; The marks; The name; The position; The data |

# Related

- [The folder map: the layout, the lines and the page](/spec/20b-folder-pictures.md)
- [The core: levels](/spec/07b-core-levels.md)
- [The core: the change](/spec/07c-core-change.md)
- [The core: the impact](/spec/07d-core-impact.md)
- [The places: boxes and rows](/spec/08a-places-rows.md)
- [The tree and the path](/spec/12d-page-tree-path.md)
- [The position and the keys](/spec/12f-page-position-keys.md)
- [Sharing: the snapshot and the link](/spec/14a-sharing.md)
- [The stable names](/spec/02d-stable-names.md)
- [The committed map](/spec/09a-committed-map.md)
- [The folder map (build ticket)](/build/tickets/24-folder-map.md)
