---
type: Spec
title: "ikarita v0 spec — the core: levels"
description: "Specifies the levels of the map, how a relation shows on a level, the boxes and the lines of each level, the picture that the places need, the data of a level for the views, where the page starts, and the neighbours of a part."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-27T22:33:00+09:00" }
---

This file specifies the levels of the map and what the core gives for each
level: its parts, its boxes, its lines, the picture that the places need,
and its counts. It also specifies where the interactive page starts and the
neighbours of each part, for the card and for the committed map.

The map data is in [The map data](/spec/02c-map-data.md), and the core
makes it as [The core: the map data](/spec/07a-core-map.md) says. This file
does not specify the marks of the change view and of the impact view (see
[The core: the change](/spec/07c-core-change.md)), the places of the boxes
(see [The places: boxes and rows](/spec/08a-places-rows.md)), or the words
of the views (see [The interactive page](/spec/12a-interactive-page.md) and
[The committed map: pages](/spec/09c-committed-map-pages.md)).

# Words of this file

- The **parent** of a part is its field `parent`. A part **contains** each
  part whose parent it is, and each part that these contain.
- The **chain** of a part P is P and each part that contains P. The chain
  of level 1 is empty.
- A **code part** is a part with the role `app` or `inside` (02a).
- **Now** is the map data of the tree that the command reads
  ([The words](/spec/01b-words.md)); for `open` and `share`, the working
  folder. The
  **compared map** is the map data of the compared point (see
  [The change view: the compared point](/spec/13a-compared-point.md)). The committed map has no
  compared map.

# The levels

**From `0.1.0-alpha.6`** (D250 to D252), the page has one more picture for each folder of the repository that holds two or more Apps, and the first picture shows these folders closed. [The folder map](/spec/20a-folder-map.md) gives the folders, their pictures and the rule box(x) with folders: an outside box is never a folder. The levels of this file stay the levels of the committed map, and the picture of each App is the same.

- **Level 1** is the set of parts with no parent (D31). Its `open` is null.
- Each part P that has parts inside has **one level**: the parts whose
  parent is P (D41). Its `open` is P. "Open" goes to that level.
- A part with no parts inside has no level. "Open" does nothing for it:
  its link goes to the code (D31). A Go package and a data store never
  have a level.
- The levels are those of now. In the interactive page with a compared
  map, a part of now also has a level when only the compared map has parts
  inside it, so that the change view can show the removed parts.
- The list of levels is sorted by `open`: level 1 first, then by stable
  name in byte order.

The **parts of a level** are the parts of now inside it, sorted by stable
name. A part is **on** the level of its parent, or on level 1.

# How a relation shows on a level

A relation between two parts inside shows on the parts that contain them
(D50). For the level of P (or level 1, with P = null), each part x of the
map is shown by one box, or by nothing. The box that shows x is **box(x)**:

1. When x is in the chain of P (x is P, or x contains P): nothing.
2. Else, take a = x, then the parent of a, and so on, up to level 1. Stop
   at the first a for which one of these is true:
   1. the parent of a is P (for level 1: a has no parent). Then box(x) is
      a, **inside** the level.
   2. the parent of a is null, or is in the chain of P. Then box(x) is a,
      **outside** the level.

So a part inside the level shows as the part of the level that contains
it, or as itself. A part outside the level shows as the part that contains
it (or is it) and is directly inside the deepest part that contains both
it and P; when no part contains both, as the part of level 1 that contains
it. That is a part of level 1, or a part directly inside a part that
contains P. On level 1 each box is inside.

A relation (from, to) gives a line between box(from) and box(to), except
when:

- box(from) or box(to) is nothing (an end is P, or a part that contains
  P);
- box(from) and box(to) are the same part;
- box(from) and box(to) are both outside.

Examples in `example-shop` (see
[The example repository example-shop](/spec/03f-example-shop.md)):

| Level of | Part x | box(x) |
| --- | --- | --- |
| `crate:shop-api` | `module:shop-api::routes::orders` | `module:shop-api::routes`, inside |
| `crate:shop-api` | `module:shop-core::pricing` | `crate:shop-core`, outside |
| `crate:shop-api` | `r2:shop-files` | `r2:shop-files`, outside |
| `crate:shop-api` | `crate:shop-api` | nothing |
| `module:shop-api::routes` | `module:shop-api::routes::orders` | itself, inside |
| `module:shop-api::routes` | `module:shop-api::auth` | `module:shop-api::auth`, outside |
| `module:shop-api::routes` | `module:shop-core::pricing` | `crate:shop-core`, outside |

| Level of | Relation | Line |
| --- | --- | --- |
| level 1 | `module:shop-api::routes::orders` → `crate:shop-core` | `crate:shop-api` → `crate:shop-core` |
| `crate:shop-api` | `module:shop-api::routes::orders` → `crate:shop-core` | `module:shop-api::routes` → `crate:shop-core` |
| `module:shop-api::routes` | `module:shop-api::routes::refunds` → `module:shop-api::auth` | `module:shop-api::routes::refunds` → `module:shop-api::auth` |
| `module:shop-api::routes` | `module:shop-api::routes` → `module:shop-api::auth` | none: an end is P |
| `module:shop-api::routes` | `module:shop-api::auth` → `crate:shop-core` | none: both ends are outside |
| `module:shop-api::routes` | `module:shop-api::routes::orders` → `module:shop-api::routes::products` | the same pair: both are inside |

# The lines of a level

One line for each pair (A, B) of boxes that at least one relation gives.
The relations of the pair are the relations **behind** the line.

```text
LevelLine   { from, to, removed, exact, direct: Relation | null,
              behind: [RelationKey], insideCount }
RelationKey { from, to }
```

- `from`, `to`: the two boxes; "from uses to".
- `exact`: true when at least one relation behind the line is exact. The
  view draws it solid; else dashed (D48). So a line between two crates
  with a Cargo dependency is always solid.
- `direct`: the relation (A, B) of the map data itself, when it exists
  (with its `found` and `exact`); else null.
- `behind`: the keys of all relations behind the line, sorted by `from`,
  then `to`.
- `insideCount`: the number of relations behind the line, minus 1 when
  `direct` is not null. These are the relations of parts inside.
- `removed`: see "The picture of a level" below.

The card says how each relation was found (D48). It writes the facts of
`found` of `direct` (each `fact` once, in the order of `found`), then the
number `insideCount`. For example, on level 1 of `example-shop`, when the
map data has `crate:shop-api` → `crate:shop-core` (`cargo-dependency`), and
the `use-line` relations to `crate:shop-core` from
`module:shop-api::routes::orders`, `::routes::products`, `::routes::refunds`
and `module:shop-api::mcp`, the line `crate:shop-api` → `crate:shop-core`
has `exact: true`, `direct` with `found: [cargo-dependency]`, and
`insideCount: 4`. The card writes "Cargo dependency, and 4 relations of
parts inside". A line with `direct: null` and `insideCount: 3`, for example
`crate:shop-store` → `d1:shop-production` from three modules of
`shop-store`, gives "3 relations of parts inside". The words of each fact
are in [The interactive page: the card](/spec/12e-page-card.md).

# The picture of a level

The places get one `LevelPicture` for each level. This interface is fixed:

```text
LevelPicture { open: StableName | null, boxes: [Box], lines: [Line] }
Box  { part, band, removed: bool }
Line { from, to, removed: bool }          // "from uses to"
band = "code" | "store" | "job" | "beside" | "uses-level" | "used-by-level"
```

## The boxes and lines of one map

For one map data and one level P:

1. Each part of the level is a box: band `code` for a code part, `store`
   for a part that is not code (data, an outside service, a job; from
   `0.1.0-alpha.7` a job has the band `job`, 21d). On level 1
   each such part is such a box.
2. Each part that is box(x) outside the level for an end of a line is a
   box. Its band is `uses-level` when it is `from` of at least one line,
   else `used-by-level`. So an outside part that uses a part of the level
   and is also used by one gets `uses-level`. An outside data store is
   always `used-by-level`.
3. The lines are those of "The lines of a level".

## With a compared map

1. Make the boxes and lines of now. When the level is not a level of the
   compared map (P is new, or had no parts inside), the compared map gives
   nothing. Else make the boxes and lines of the compared map with the
   same steps, on its own tree.
2. Each box of now is a box, with its band of now and `removed: false`.
3. Each box of the compared map whose part has no box of now is a box with
   its band of the compared map. Its `removed` is true when the part is not
   in now, or when its band of the compared map is `code` or `store` (the
   part is in now on a different level, for example a Go package under a
   new Go module); else false. (An outside part of now whose lines are all
   removed is not removed; the places see that only the change view shows
   it.) So a box of the compared map is never a box of now (08a).
4. Each line of now is a line with `removed: false`. Each line of the
   compared map whose pair (from, to) is not a line of now is a line with
   `removed: true`, and its fields of the compared map.
5. With no compared map, nothing is removed.

The band of a box of now uses only the lines of now. So the compared point
never changes the band, the row or the order of a part of now.

## Its rules

- Each part has at most one box. Each pair (from, to) has at most one
  line.
- No line goes to or from the open part. No line has the same part at both
  ends. No line goes between two outside boxes.
- Each line to or from a removed box is removed.
- The boxes are sorted by `part`, the lines by `from`, then `to`, in byte
  order.

Each other rule of the places (the rows, the boxes that only the change
view shows) is in [The places: boxes and rows](/spec/08a-places-rows.md).

# The picture of an App with a request

The level of an App with the stations `way-in` and `answer` shows the open
folders of the request in place of the parts directly in the App (33a). Its
boxes are the frames, the stations and the small boxes in them; its lines are
the lines between these boxes. The other rules of this file do not change: a
relation of a part that has no box shows on the nearest part above it. Each
other level has only the parts directly in it. The names of the levels, the
neighbours of the card and the committed map keep their levels.

# The data of a level for the views

For each level, besides its picture, the core gives:

```text
Level      { open, parts: [StableName], lines: [LevelLine], facts: LevelFacts }
LevelFacts { parts, relations, outside, noDescription }
```

- `parts`: the parts of the level (now), sorted by stable name.
- `lines`: all lines of the picture, with the fields of "The lines of a
  level", in the order of the picture.
- `facts`, for the line at the bottom of the page (D46): `parts` is the
  number of parts of the level; `relations` is the number of lines of now;
  `outside` is the number of outside boxes of now; `noDescription` is the
  number of code parts of the level with a null description. Removed boxes
  and removed lines are not counted.

Level 1 of `example-shop` has 9 parts and 12 relations, no outside box,
and 1 part with no description (`shop-notify`). The page writes these
counts and the entries of `notLookedFor` (see
[The interactive page](/spec/12a-interactive-page.md)).

# Where the page starts

- **Home** is level 1, in the structure view, with no part selected
  (D104, D109).
- When level 1 has exactly one code part, and that part has a level, home
  has that part open (D42, D109). Data stores do not count. The core gives
  this as `homeOpen`: that part, or null.
- The rule has one step only: when the open part again has only one code
  part inside, that part is not opened (D109 names only level 1).
- The page starts at home, unless its start position says a different
  position (see
  [The interactive page: the position](/spec/12f-page-position-keys.md)). A
  click on "ikarita" goes home (D104).
- The path, the tree and the Escape key can still show level 1 (D109),
  when it is another picture than home (D1078). The
  automatic open applies only at the start and at home.

Example: in `rust-one-crate`, level 1 has one crate and no data store. When
that crate has modules, home has it open; else home is level 1. `example-shop` has 7 code parts on level 1, so
home is level 1 with nothing open. When one App answers the requests of the
repository, home has that App open: the rule and its exceptions are in
[33f](/spec/33f-request-map-rails.md), "The first picture" (D887, D899, D909).

## One picture for the App in the root folder

When home has an App of the root folder open, its picture is also the one
of the repository (D1078). Before, the page had two pictures with the same
name, and the first row of the tree opened the one that says less. The
picture of the App also has, below its frame:

- Each other App of level 1, in the band `beside`: a full box with its
  kind, its name, the first sentence of its description and `N inside ›`.
  With more than six of them, only the ones that are no library; with more
  than six of these, none. The top folder of an App with no box keeps its
  quiet box, which opens the picture of the folder.
- Each data store of level 1, and the first six services and web addresses
  that no part of the App uses, by stable name, the services first.
- The jobs, at most six with the ones that the picture already has.
- The number of the others in the head: `3 more outside, in the list`. The
  list has each of them under `Outside the folder`.
- The lines of level 1 between two of these boxes. A box that only the App
  itself uses, or a job that runs the App, has a line from or to the frame
  of the App. A service that only a file of the App names keeps its words
  and has no line (D898). With more than three jobs to one box, their lines
  show only with their box (D775).

The change of another App has its mark there, also when nothing in the App
changed. An App with neither a request nor a flow (33a, 33c) keeps both
pictures when level 1 has a box that its picture has not: the picture of
08a has no place for it. A repository whose home is level 1, or an App in
another folder, keeps both pictures: the view from outside helps there.

# The neighbours of a part

The card and the committed map show what a part uses and what uses it
(D40, D43), direct, with the number of indirect parts (D49). The
neighbours of a part S come from the level that S is on (the level of its
parent, or level 1), seen with now only:

```text
Neighbours { part, uses: [Neighbour], usedBy: [Neighbour],
             indirectUses, indirectUsedBy }
Neighbour  { part, exact, direct: Relation | null, insideCount }
```

1. `uses`: for each line of now (S, B) of that level, one item for B.
   `usedBy`: for each line of now (A, S), one item for A. B or A can be an
   outside box of that level. The fields `exact`, `direct` and
   `insideCount` are those of the line, so the card can say how it was
   found (D48).
2. The **indirect walk** goes on the lines of now of the same level, the
   same graph as the impact view on that level (see
   [The core: the impact](/spec/07d-core-impact.md)). Start at S with depth
   0. Visit the parts in rounds: in round k, each part that a line of now
   reaches from a part of depth k − 1 (from → to for `uses`, to → from for
   `usedBy`) and that has no depth yet gets depth k.
3. `indirectUses` is the number of parts with a depth of 2 or more in the
   `uses` walk; `indirectUsedBy` the same in the `usedBy` walk. A part
   with depth 1 is direct, and never counts as indirect.
4. The open part of a level has the neighbours of its own box on the level
   above. The card of the open part shows them.

Examples on level 1 of `example-shop`:

| Part | Uses (direct) | Indirect | Used by (direct) | Indirect |
| --- | --- | --- | --- | --- |
| `crate:shop-store` | `crate:shop-core`, `d1:shop-production`, `r2:shop-files` | 0 | `crate:shop-admin`, `crate:shop-api`, `crate:shop-cli` | 0 |
| `crate:shop-core` | none | 0 | `crate:shop-admin`, `crate:shop-api`, `crate:shop-cli`, `crate:shop-notify`, `crate:shop-store` | 0 |
| `d1:shop-production` | none | 0 | `crate:shop-store` | 3 |
| `r2:shop-files` | none | 0 | `crate:shop-api`, `crate:shop-store` | 2 |

For `d1:shop-production` the card writes "Indirect: 3 more parts, through
the parts above": `shop-api`, `shop-admin` and `shop-cli`, which use
`shop-store`. The committed map gives the same numbers (D49).

The core gives `Neighbours` to the committed map. The interactive page
makes them itself from the lines of the level in the snapshot, with the
same rule, so the snapshot does not hold them
([Sharing](/spec/14a-sharing.md), "The neighbours on the page").

# Sameness

The levels depend only on the map data (and on the compared map for the
removed boxes and lines). Each list has a fixed order, in byte order of the
stable names:

| List | Order |
| --- | --- |
| The levels | level 1, then by `open` |
| `parts` of a level | by stable name |
| `boxes` of a picture | by `part` |
| `lines` of a picture and of a level | by `from`, then `to` |
| `behind` of a line | by `from`, then `to` |
| `uses`, `usedBy` of the neighbours | by `part` |

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D31 | The levels |
| D40, D43 | The neighbours of a part |
| D41 | The levels |
| D42, D104, D109 | Where the page starts |
| D1078 | One picture for the App in the root folder |
| D46 | The data of a level for the views |
| D48 | The lines of a level; The neighbours of a part |
| D49 | The neighbours of a part |
| D50 | How a relation shows on a level |

# Related

- [The map data](/spec/02c-map-data.md)
- [Example repositories](/spec/03b-example-repositories.md)
- [The core: the map data](/spec/07a-core-map.md)
- [The core: the change](/spec/07c-core-change.md)
- [The places: boxes and rows](/spec/08a-places-rows.md)
- [The committed map: pages](/spec/09c-committed-map-pages.md)
- [The interactive page](/spec/12a-interactive-page.md)
- [The interactive page: the card](/spec/12e-page-card.md)
- [The change view: the compared point](/spec/13a-compared-point.md)
