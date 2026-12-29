---
type: Spec
title: "ikarita v0 spec — the core: the change"
description: "Specifies what the core calculates for the change view: the change of each part, of each relation and of each line, the mark \"may be affected\", the mark \"description not updated\", the counts of a level, the data that the page gets, and the tests."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-29T21:11:00+09:00" }
---

This file specifies what the core calculates for the change view: the
change of each part, relation and line, the marks "may be affected" and
"description not updated", and the counts of a level. It also gives the
data that the page gets. The impact view is in
[The core: the impact](/spec/07d-core-impact.md).

It does not specify how the tool finds the compared point, makes its map,
or finds the age of a description (see
[The change view: the compared point](/spec/13a-compared-point.md) and
[The change view: the age of a description](/spec/13b-description-age.md)),
the levels and their lines (see [The core: levels](/spec/07b-core-levels.md)),
or the colours, signs and words of the marks (see
[The interactive page: the views and the marks](/spec/12c-page-views.md)).

# The two maps

- **Now** is the map data of the tree that the command reads
  ([The words](/spec/01b-words.md)); for `open` and `share`, the working
  folder at the moment of the command, with the changes that are not
  committed (D89).
- **Before** is the map data of the compared point: one commit
  ([The change view: the compared point](/spec/13a-compared-point.md)).
- Each map has its `PartContent` list
  ([The core: the map data](/spec/07a-core-map.md)).
- With no compared point, or when the map of the compared point cannot be
  made, there is no change data. The change view then shows no mark and
  says why.
- **(D1013) A file that only one of the two maps could not read makes no
  change.** `Unread` of [the description files](/spec/29a-description-file.md)
  names these files. The compared map gets, before the comparison:
  - the parts that it lacks because of its own file, with their contents, and it
    loses the parts that now lacks because of a file of now. Such a part has its
    code in the folder of the file (the root folder for a file at the root), or
    it is a data store or a service. A part that holds only such parts goes and
    comes with them;
  - for a data store or a service of both maps, the fields of now;
  - for each other part of both maps, the addresses and the pages that only the
    map with the file lacks;
  - for a part in such a folder, the relations of now.

  So no part, address or relation is new or removed because of the file. A real
  change in another folder, and changed code in a part of both maps, still show.
  A file that both maps could not read hides the same in both, and a template of
  new projects hides nothing: neither counts. The page says which file it is
  ([12a](/spec/12a-interactive-page.md), "The note").
- The tool calculates all the data of this file. The script in the page
  only shows it (D91).
- A snapshot holds the same change data as the page of the developer, so
  it shows exactly what the developer saw (D80).

# The change of a part

Parts of the two maps are the same part when their stable names are equal
(D34).

| Change | When |
| --- | --- |
| `new` | The part is in now and not in before. |
| `removed` | The part is in before and not in now. |
| `changed` | The part is in both, and its own content or one of its own fields is different (below). |
| null | The part is in both, and nothing of it is different. |

Besides `change`, each part of now that is not `new` has the flag
`changedInside`: true when at least one part that it contains (at any
depth, in now or in before) is `new`, `changed` or `removed` (D44). A
`new` part and a `removed` part always have `changedInside: false`: their
mark covers the parts inside them. The two values stay apart in the
data. A part with `change: "changed"` can also have
`changedInside: true`.

## What "changed" compares

A part that is in both maps is `changed` when one of these is different
between its item in before and its item in now:

1. **Its own content**, from its `PartContent`:
   - `files`: the list of pairs (path, hash), as a whole. A new file, a
     removed file, a moved file and a file with a different hash each
     make the part changed. The hash of a file does not include the lines
     of the modules written inside it (`07a`).
   - `span`: the hash of the span of a module written inside a file. It
     does not include the lines of the modules written inside that module.
   - for a data store: its `facts`, as a whole (the list of pairs (name,
     value), in order).
2. **Its own fields** in the map data: `parent`, `label`, `outputs`,
   `tags`, `facts`, the texts of `description` (`docComment.text` and
   `manifestDescription.text`), the entry points (each `interface`, `label`
   and `pattern`) and the pages (each `label` and `pattern`).

These fields come from the files of the part, so a change of one of them
normally comes with a change of a file. Rule 2 still applies alone: a box
or a card that shows a different text is never shown as unchanged (D139). Rule 2
does not compare places (`code`, the `place` and the `lastLine` of a
text, the `place` of an entry point or a page) and does not compare `span`
line numbers: lines added above a
part do not change it.

The relations of a part do not make it changed. A new or removed relation
shows as a line (see below).

So:

- A part with only a change inside it has `change: null` and
  `changedInside: true`.
- A renamed or moved part is one part `removed` and one part `new` (D34).
- Each part inside a removed part is `removed`, because no part of now has
  its stable name. Each part inside a new part is `new`.
- A part whose parent is different in the two maps (for example a Go
  package after a new `go.mod` in a folder above it) is `changed`.

## The mark of a part

The views show one change mark for a part (D44, D99):

| `change` | `changedInside` | Mark |
| --- | --- | --- |
| `new` | any | new |
| `removed` | any | removed |
| `changed` | any | changed |
| null | true | changed |
| null | false | none |

The legend of the change view says "changed, or a part inside it changed"
for the mark "changed" (D44). The card can say which case it is, from the
two values (see [The interactive page: the card](/spec/12e-page-card.md)).

The tree of the interactive page shows only the marks new, changed and
removed, from this table (D107). It never shows "may be affected".

# The change of an entry point and of a page

The card and the committed map list the entry points and the pages of a
part. The change view marks each one that is new or removed (D7, D99).

- An entry point is the same item in the two maps when its owner (the
  part whose list holds it), `interface`, `label` and `pattern` are
  equal. A page is the same item when its owner, `label` and `pattern`
  are equal. The place is not compared: lines added above an item do not
  change it.
- For a part that is in both maps: an item of now that is not in before
  is `new`; an item of before that is not in now is `removed`.
- A part that is `new` or `removed` lists no item change: the mark of the
  part covers its items.
- An item that moves to a different owner is `removed` on the old owner
  and `new` on the new owner.
- A part with a new or removed item is `changed`, by rule 2 above.

# The change of a relation and of a line

A **relation key** is the pair (`from`, `to`) of a relation.

- A relation is `new` when its key is in now and not in before.
- A relation is `removed` when its key is in before and not in now.
- Else it has no change. A change of `exact` or of `found` alone is not a
  change of the relation.

The lines of a level come from the relations behind them (D50,
[The core: levels](/spec/07b-core-levels.md)). The core makes the lines of
a level for now and for before, each from its own map. Then:

- A line is `new` when its pair (from, to) is a line of the level in now
  and not in before.
- A line is `removed` when its pair is a line of the level in before and
  not in now. This is the `removed: true` of the picture.
- Else the line has no change mark. So a line that has at least one
  relation behind it in before and at least one in now is not marked,
  also when all the relations behind it are different.

When the level is not a level of before (its open part is new, or had no
parts inside), each line of the level is `new`.

When the two maps have the same tree around the line, this is the same as
the rule of the prototype that the owner accepted: a line is new when all
the relations behind it are new, and removed when all of them are removed.

A new line and a removed line carry their sign (D99). The page draws a
removed line with a dash (see
[The interactive page: the views and the marks](/spec/12c-page-views.md)).

# "May be affected"

The change view also marks the parts that may be affected: a part that
directly uses a changed part, and a data store that a changed part uses
(D51). A content folder and a static folder are no such data store
(D546). The core calculates this mark for each level, on the boxes and the
lines of that level, in these steps:

1. Let M be the set of the boxes of the level, inside and outside, whose
   part has a change mark (new, changed or removed; "changed" includes a
   change only inside).
2. Take each line of the level, new, removed or with no change. The
   removed lines count, so that a part that still names a binding of a
   removed data store is marked.
3. A box that is not in M gets the mark "may be affected" when:
   - it is `from` of a line whose `to` is in M; or
   - it is a data store, and it is `to` of a line whose `from` is in M,
     and a relation behind the line has a fact that is not `reads-folder`,
     `served-folder` or `served-folder-above`: code that only reads a
     folder of files cannot change it (D546).
4. The open part has no box on its own level. Its mark is the mark of its
   box on the level above.

Rules:

- A part with a change mark never gets "may be affected". The change mark
  wins.
- The mark is direct only: a part that uses a part that may be affected
  does not get the mark (D51).
- The mark belongs to one level. The same part can have it on one level
  and not on a different level, because the lines are different. The card
  shows the mark of the box on the level that is shown.
- A data store gets "may be affected" only by the second case: a data
  store uses no part.

# "Description not updated"

A part has the mark "description not updated" when all of these are true
(D53):

1. its `change` is `changed` (not `new`, not `removed`, and not only
   `changedInside`);
2. its description is not null in before and not null in now;
3. the text of `docComment` and the text of `manifestDescription` are each
   equal in the two maps (a null text is equal only to a null text).

A data store never has the mark: its description is always null (D52). A
part with no description has no mark, because the card already says "no
description in the code" (D52). The mark is a property of the part; each
view that shows the part with its change mark also shows it.

# The counts of a level

The change view starts with the number of boxes for each mark (D99, D1133),
for the level that is shown:

```text
+1 new · ~4 changed · −1 removed · !3 may be affected Boxes in this picture, compared with main (d92992e).
```

This is level 1 of the pair `example-shop-before` and `example-shop`
([The change: tests](/spec/07f-core-change-tests.md)).

1. Take the boxes of the picture of the level that the change view shows:
   the parts of the level, the removed parts of the level, and the outside
   boxes (also the outside boxes that only the change view shows). The box
   of the open part does not count.
2. Count each box once, by its mark: new, changed (also a change only
   inside), removed, may be affected.
3. A box with no mark is not counted.

So the counts are the marks that the reader sees on the stage. A count of
0 is shown too. The words and signs are in
[The interactive page: the views and the marks](/spec/12c-page-views.md).

# The data of the change

The core gives this data to the page and to a snapshot. The names are the
names of the JSON keys. [The interactive page](/spec/12a-interactive-page.md)
and [Sharing](/spec/14a-sharing.md) own the complete page data.

```text
Change       { parts: [PartChange], removedParts: [Part],
               levels: [LevelChange] }
PartChange   { part, change, changedInside, descriptionNotUpdated,
               entryPoints: [ItemChange], pages: [ItemChange],
               files: [Path] }     // only for a changed folder part
ItemChange   { item: EntryPoint | Page, change }   // change: "new" | "removed"
LevelChange  { open, boxes: [BoxMark], lines: [LineChange], counts: Counts }
BoxMark      { part, mark }        // mark: "new" | "changed" | "removed" | "may-be-affected"
LineChange   { from, to, change }  // change: "new" | "removed"
Counts       { new, changed, removed, mayBeAffected }
```

- `parts`: one item for each part of now or of before that has a change, a
  `changedInside` or a `descriptionNotUpdated`. `change` is `new`,
  `changed`, `removed` or null. Sorted by `part`.
- `entryPoints`, `pages`: the items with a change, in the order of the
  model ([The content of a part](/spec/02b-part-content.md)). `item` is
  the `EntryPoint` or the `Page` of the model, with its fields of now for
  a new item and of before for a removed item.
- `files`: the new, changed and removed files of a content folder or a
  static folder with `change: "changed"`, in byte order, all of them
  ([28a](/spec/28a-content-and-static-folders.md), D507). Each other part has no
  key `files`.
- `removedParts`: the `Part` of before (the form of
  [The map data](/spec/02c-map-data.md)) of each removed part, with all
  its fields, sorted by `name`, so that the page can draw its box and its
  card. The card of a removed part takes from this item its name, kind,
  outputs and description, and the tree takes its `parent`, to find its
  highest removed ancestor (see
  [The interactive page: the card](/spec/12e-page-card.md)). The page
  needs no other data for it: a removed part has no neighbours of now and
  no age of its description.
- `levels`: one item for each level of the page, in the order of the
  levels of `07b`. `boxes` holds each box of the level with a mark,
  sorted by `part`. `lines` holds each line with a change, sorted by
  `from`, then `to`.
- The page takes `removed` of a box and of a line from the places
  ([The places: boxes and rows](/spec/08a-places-rows.md)); it is the
  same as `removed` here.
- With no change data, the page data holds `change: null` and the reason
  ([The change view: the compared point](/spec/13a-compared-point.md)).
- The impact view needs no data of its own
  ([The core: the impact](/spec/07d-core-impact.md)).

# Tests

The marks of a folder box, its inside counts and the place of a removed part of the compared map in a folder of now are in [The folder map](/spec/20a-folder-map.md), "The marks of a folder" (D254).

[The core: the tests of the change](/spec/07f-core-change-tests.md) gives
the expected change data of `example-shop` and the cases that the tests
must cover.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D34 | The change of a part |
| D1013 | The two maps |
| D38, D80, D89 | The two maps |
| D44 | The change of a part; The mark of a part |
| D50 | The change of a relation and of a line |
| D51 | "May be affected" |
| D52, D53 | "Description not updated" |
| D91 | The two maps |
| D7, D99 | The change of an entry point and of a page |
| D99 | The change of a relation and of a line; The counts of a level |
| D107 | The mark of a part (the tree) |
| D139 | What "changed" compares |

# Related

- [The map data](/spec/02c-map-data.md)
- [Example repositories](/spec/03b-example-repositories.md)
- [The smaller examples](/spec/03d-small-examples.md)
- [The example repository example-shop](/spec/03f-example-shop.md)
- [The core: the map data](/spec/07a-core-map.md)
- [The core: levels](/spec/07b-core-levels.md)
- [The core: the impact](/spec/07d-core-impact.md)
- [The core: the tests of the change](/spec/07f-core-change-tests.md)
- [The places: boxes and rows](/spec/08a-places-rows.md)
- [The interactive page](/spec/12a-interactive-page.md)
- [The interactive page: the views and the marks](/spec/12c-page-views.md)
- [The interactive page: the card](/spec/12e-page-card.md)
- [The change view: the compared point](/spec/13a-compared-point.md)
- [The change view: the age of a description](/spec/13b-description-age.md)
- [Sharing: the snapshot and the link](/spec/14a-sharing.md)
