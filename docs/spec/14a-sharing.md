---
type: Spec
title: "ikarita v0 spec — sharing: the snapshot and the link"
description: "Specifies the two ways to share a map, the snapshot document that the local page and a shared link both hold, what a snapshot must never hold, and the form of a shared link and of the address of a share service."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-29T21:11:00+09:00" }
---

This file is the first of six files on sharing. It specifies the two ways
to share a map, the snapshot (the one JSON document that the page draws),
and the form of a shared link. The other files:

| File | Subject |
| --- | --- |
| [The share service](/spec/14b-share-service.md) | the service: API, time, storage, expiry, limits, views |
| [Sharing: the commands](/spec/14c-share-commands.md) | `ikarita share`, the local record, `ikarita unshare`, `share --list` |
| [Sharing: the lock](/spec/14d-share-lock.md) | the lock of a snapshot, byte for byte, and its test vector |
| [Sharing: the shared page](/spec/14e-shared-page.md) | what the browser does with a link, the messages, the safety of the pages |
| [The share service: safety and own hosting](/spec/14f-share-service-safety.md) | the log, what an operator can see, abuse, a service of a company |

This file does not specify the content of the pieces that a snapshot holds:
the map data is in [The map data](/spec/02c-map-data.md), the places in
[The places: boxes and rows](/spec/08a-places-rows.md), the levels and the
neighbours in [The core: levels](/spec/07b-core-levels.md), the change
data in [The core: the change](/spec/07c-core-change.md), the compared
point in [The compared point](/spec/13a-compared-point.md), the ages of
the descriptions in
[The age of a description](/spec/13b-description-age.md), the links to
the code in [The card](/spec/12e-page-card.md), and the position text in
[The position](/spec/12f-page-position-keys.md).

# The two ways to share

v0 has two ways to share a map with a team (D82). Both share a fixed
snapshot: exactly what the developer saw at that moment (D80).

| Way | Command | What it needs | Who can read the map |
| --- | --- | --- | --- |
| The file | `ikarita open --out <file>` | nothing: no network, no service | each person who has the file |
| The link | `ikarita share [position]`, or the button `Share` of the page of `ikarita open` | the network and a share service | each person who has the complete link, until it stops (D83, D85) |

- **The file.** `ikarita open --out <file>` writes the normal interactive
  page to `<file>` and opens no browser (D82). The page is not locked. The
  developer puts the file on a host or sends it. A company that permits no
  outside service puts the file on an internal host (D90). After it writes
  the file, the command prints one more line:
  `The page is not locked: each person who has this file can read the map.`
- **The link.** `ikarita share` locks the snapshot on the computer of the
  developer, sends the locked bytes to the share service, and prints a
  short link (D82, D83). The key is only in the link. The button `Share`
  of the local page does the same in the browser, after a click, and
  copies the link (D192;
  [Sharing: the commands](/spec/14c-share-commands.md), "Share from the
  page").

[The commands: open, skill, share and hook](/spec/10c-commands-open-skill.md)
has the full reference of `open` and `share`.

A page holds the snapshot and nothing else of the repository. So the
rules of "What a snapshot must never hold" apply to each page: the local
page, the file and the shared page.

# The snapshot

A snapshot is one JSON document. It is the data of the interactive page at
one moment. The local page and the shared page draw the same document with
the same source files of the view (D84, D89); each holds only the script
files that it can run (D335):

- `ikarita open` makes the snapshot and puts it into the page
  ([The interactive page](/spec/12a-interactive-page.md) says how).
- `ikarita open --out <file>` does the same, in a file.
- `ikarita share` makes the snapshot with the same code, locks it and sends
  it. So `share` sends what `open` shows at that moment (D89).

A snapshot never changes after it is made (D80). The tool never edits a
snapshot; a new run makes a new one.

## The top level

**From the description files** the snapshot is version 9: its `now` is map data of format 7 ([29a](/spec/29a-description-file.md), D548). A description has the key `descriptionFile` (`text`, `by`, `at`, `commit`, `codeChanged`) only for a part with an entry. The key `descriptionFiles` at the top level is null, but in a page of the local server it holds, for each description file, its path, its revision and whether git ignores it. The keys of the template of `0.1.0-alpha.10` are gone (D590).

**From the list "Parts" as a tree** the snapshot is version 11: it has the key `tree` after `folders`, and a part whose row is the file of its code has no `code.path` (D751). The map data stays format 8, so the committed map and `map.json` do not change.

**From the path of a request** the snapshot is version 12: its `now` is map data of format 9, and the places have the optional keys of the frames, the rows, the words and the quiet boxes ([08a](/spec/08a-places-rows.md), "The output"; D770).

**From the addresses to check** the snapshot is version 13: the key `reach` after `now` has one row for each file that a route reaches, `[path, [exact, approximate]]`, sorted by path (D786). A route is an entry point `rest`; the pages of the parts follow with the next numbers (D921). Each of the two lists has the first and the last number of each run of routes: `[0, 3, 7, 7]` is 0, 1, 2, 3 and 7. The number of a route is its place in the list of the entry points `rest` of `now.parts`, in their order. The key is not there when the map follows no request. The key `notFollowed` after it has one row for each App with such a way, `[App, end of the paths, sentence]` (D793). A level whose first picture hides something that changed has the key `changed`, `{ places, data }`: the picture of the view Change (D794). The other views never read it.

**From one address** the snapshot is version 14: the key `ways` after `reach` has the way of each address, one row for each file ([35a](/spec/35a-follow-one-address.md), "The data"; D850). It is not there when the map follows no request. A box of the places has the key `changeOnly` only when it is true: this gives the page of `example-fleet` the room for the frames of D839.

**From the path of a request for Rails** the snapshot is version 16 (D897): a box and a line of the picture of a request say the tables of the models and what the App does with a service ([33f](/spec/33f-request-map-rails.md)), for Rails, CakePHP and Laravel. The fact of the file that chooses a database can have a line (D896).

**From the path of a request for Rust** the snapshot is version 15 (D849): the places can have the optional keys of [33c](/spec/33c-request-map-rust.md) (`flow`, `kind`, `aside`, [08a](/spec/08a-places-rows.md)). A level whose `+N more` hides helpers has the key `full`, `{ places, data }`: the picture with each one. `removed` and `changeOnly` of a box and `removed` of a line are there only when they are true, so the page of `example-fleet` is smaller. The key `canReach` after `notFollowed` is the list of the Apps whose routes can reach a file and do not always do it (D871); it is not there when it is empty.

**From the way of an address for Rust** the snapshot is version 17 (D900): a row of `ways` has a fourth item, a use can have the kind `shows`, and the key `wayLimits` after `ways` has what the ways of each App leave out ([35a](/spec/35a-follow-one-address.md), "The data"). It is not there when it is empty.

**From the path of a request for Next.js** the snapshot is version 18: its `now` is map data of format 10 ([33g](/spec/33g-request-map-nextjs.md), D914, D940). A view of format 9 has no words for the new facts `runs-in`, `calls-route` and `calls-action`, so it must refuse the map.

**From the addresses to check for Rails** the snapshot is version 19 (D959): the lists of `reach` have the addresses of a Rails app, and the page has the approximate ones in one closed row ([33h](/spec/33h-request-map-rails-addresses.md), D956). The form of the data did not change.

**From the way of an address for Next.js** the snapshot is version 20: a use of `ways` can have the kinds `asks`, `gap`, `once`, `through` and `package` and a sixth item, and the keys `wayPieces` and `wayStarts` are new ([35c](/spec/35c-follow-one-address-nextjs.md), "The data"). They are not there when they are empty. The map data keeps format 10.

**From the levels with each value one time** the snapshot is version 21 (D1096): a level is its picture, and each other picture of it has only what is different: see "The levels". The keys `places`, `data`, `changed` and `changeOnly` of the versions before are gone, and `full` has another form. The map data keeps format 10.

**From the PHP reader** the snapshot is version 10: its `now` is map data of format 8 ([31d](/spec/31d-php-examples.md), D575).

**A snapshot that leaves the computer has no name of a person** (D596). In the modes `shared` and `file`, `by` is `a person` for each text that a person wrote, also in the parts of the change; `<tool>/<model>` and `unknown` stay. The mode `local` has the name.

**From the content folders and the static folders** the snapshot is version 8: its `now` is map data of format 6, and the change of a changed folder part has the key `files` ([28a](/spec/28a-content-and-static-folders.md), D543). Only that part has the key: the one exception to "each key always present", so that the page of `example-fleet` does not grow. For the same reason `now.notLookedFor` holds only the entries with a place: the page shows no other one (12e), and the README of the committed map shows all.

**From `0.1.0-alpha.8`** the snapshot is version 6: its `now` is map data of format 4 ([22d](/spec/22d-addresses-view.md), "The data", D316).

**From `0.1.0-alpha.8`** the snapshot is version 6: its `now` is map data of format 4 ([22d](/spec/22d-addresses-view.md), "The data"). The map data has the facts `address` and `calls` and the name `host`.

**From `0.1.0-alpha.7`** the snapshot is version 5: its `now` is map data of format 3 ([21d](/spec/21d-services-view.md), "The data", D285).

**From `0.1.0-alpha.6`** the snapshot is version 4: it has the key `folders` after `homeOpen`, one level for each folder, the head, the path and the route `contains` in the places, and the inside counts in `change` ([The folder map](/spec/20a-folder-map.md), "The data", D251). The map data stays format 2.

```text
Snapshot {
  snapshot:    integer          // the version of this document: 2 in v0
  made:        string           // the date and time of the snapshot, UTC
  mode:        string           // "local", "file" or "shared"
  repository:  string           // the name of the repository
  commit:      Commit | null    // HEAD; null when the repository has no commit yet
  uncommitted: boolean          // the map includes changes that are not committed
  start:       string           // the start position; "" is home
  homeOpen:    string | null    // the open part of home
  tree:        { words: [string], rows: [Row] }  // the list "Parts"
  now:         SnapshotMap      // the map data of the working folder
  reach:       [[string, [[integer], [integer]]]]  // optional
  ways:        [[string, [Line], [Function], [[integer], [integer]]]]  // optional (35a)
  wayLimits:   [[string, [string], [string]]]  // optional (35a)
  notFollowed: [[string, string, string]]  // optional
  canReach: [string]                       // optional
  compared:    Compared         // the compared point, or why there is none
  unread:      Unread           // optional (D1013)
  change:      Change | null    // the change data
  levels:      [SnapshotLevel]  // the places and the data of each level
  ages:        [DescriptionAge] // the age of each description, as it was
  codeLinks:   CodeLinks        // the base addresses of the links to the code
}
Commit        { id: string }
Compared      { case: string, commit: string | null, time: string | null,
                since: string | null, message: string | null }
Unread        { structure: [string], change: [string], impact: [string] }
```

`SnapshotLevel` is in "The levels".

| Key | Content | Owner of the format |
| --- | --- | --- |
| `snapshot` | `21` (`1` before D162, `2` before D214, `3` before D251 and D263, `4` before D285, `5` before 0.1.0-alpha.8) | this file |
| `made` | RFC 3339 in UTC with seconds and `Z`: `2026-12-13T08:15:42Z` | this file |
| `mode` | `local` for `open`, `file` for `open --out`, `shared` for `share`; what it changes | [The interactive page](/spec/12a-interactive-page.md) |
| `repository` | the name of the repository: the name of the folder of the main worktree, for example `example-shop` | [The core: the map data](/spec/07a-core-map.md) |
| `commit.id` | the full object name of `HEAD`, lowercase hexadecimal (40 or 64 characters) | this file |
| `uncommitted` | see below | this file |
| `start` | the position text given to `open` or `share`, in its canonical text; `""` when none was given | [The position](/spec/12f-page-position-keys.md) |
| `homeOpen` | the part that home has open, or null | [The core: levels](/spec/07b-core-levels.md) |
| `folders` | the folders of the map of now, sorted by `name`: `{ name, path, label, holder, items, relations }` | [The folder map](/spec/20a-folder-map.md) |
| `tree` | the rows of the list "Parts": see "The list Parts" | this file; the rules: [The list](/spec/12d-page-tree-path.md) |
| `now` | the map data of the working folder, without the keys that the page never reads: see "The map data in the snapshot" | [The map data](/spec/02c-map-data.md); the keys left out: this file |
| `compared` | the compared point (D8, D80): below | this file; the cases and the words: [The compared point](/spec/13a-compared-point.md) |
| `unread` | what the note says in each view about the files that a map could not read, with their path and line (D1013). The tool makes the words, because the script of the page has a limit. Not there when each file was read. The reason of the fault stays in the terminal, because it can have words of the file. The version of the snapshot stays: a view that does not know the key shows a correct picture with one sentence less | [The page](/spec/12a-interactive-page.md), "The note" |
| `change` | what is new, changed, changed inside, removed and may be affected, with the content of each removed part (in the form of a part of `now`), and the new and removed entry points and pages of each part (`PartChange.entryPoints`, `pages`: `ItemChange`); null when `compared.case` is not `look`, `parent` or `since` | [The core: the change](/spec/07c-core-change.md) |
| `levels` | one item for level 1, for each part that has parts inside and for each folder, sorted by `open` (null first, then byte order): see "The levels" | this file; the values: [The places: boxes and rows](/spec/08a-places-rows.md) and [The core: levels](/spec/07b-core-levels.md) |
| `ages` | the age of each description, as it was at the moment of the snapshot (D53, D89); the page of the local server has only the ones that are known when it opens, and its button Share adds the others (D974) | [The age of a description](/spec/13b-description-age.md) |
| `codeLinks` | `{ now, before, notCommitted }` | [The card](/spec/12e-page-card.md) |

- `uncommitted` is true when the `git status` call of "Now" in
  [The compared point](/spec/13a-compared-point.md) prints at least one
  entry (D89).
- The short commit that a page shows is the first 7 characters of
  `commit.id`.
- `compared.case` is `look`, `parent`, `since`, `first-commit`,
  `shallow`, `no-commit` or `failed` (the cases of
  [The compared point](/spec/13a-compared-point.md); `failed` is "the map
  of the compared point failed"). `commit` is the full compared commit
  (null for `first-commit`, `shallow` and `no-commit`). `time` is the time of the case, as
  [The compared point](/spec/13a-compared-point.md) defines it for each
  case (the time of the look, or the author date of the compared commit),
  in the form of `made`; for `failed`, the author date of the compared
  commit; null for `first-commit`, `shallow` and `no-commit`. `since` is, for
  `since`, the words of `13a` that name the point, for example `main (d92992e)`
  (D1134), else null; `message` is the one-line message for
  `failed`, else null. The page makes the words of `13a` from these
  values, and shows `time` as "the full time" of `13a`.
- With `--since <revision>`, the case is `since` (D80). Else it is the
  default rule of `13a`. The "last looked" marker of the person who opens
  the page is never used (D80).
- The snapshot holds no neighbours: the page makes them (below).
- The snapshot holds no key that the page never reads (D162). A later
  change that makes the page read a key that this file leaves out adds
  it again, with 1 more to `snapshot`.
- The snapshot holds no date when the link stops. The share service gives
  that date ([The share service](/spec/14b-share-service.md)), because the
  time of the service decides it. So `open` and `share` make the same
  document.

## The levels

A level can have four pictures: the one of the views Structure and Impact,
the one of the view Change, and the same two with each helper that `+N more`
hides ([33c](/spec/33c-request-map-rust.md)). Most of their values are the
same. So the snapshot has each value one time (D1096). Nothing is left out:
the reader of the page makes the complete pictures from it.

```text
SnapshotLevel { open: string | null, ...Picture, change?: Picture,
                full?: { ...Picture, change?: Picture } }
Picture { width, height, frame: { x, y, width, height } | null, head,
          path: [{ name, x, y, width }], contains, parts: [Name],
          facts: { parts, relations, outside, noDescription },
          boxes: [Box], lines: [Line], rows?, request?, groups?, quiet?, flow? }
Name    integer | string
Box     { part: Name, ... } | [integer, x, y] | integer
Line    [from: Name, to: Name, direct: integer | null, insideCount: integer,
         kind: integer, path?, x?, y?, word?] | integer
```

- **The picture of the level** is the one of Structure and Impact: the
  places of now ([08a](/spec/08a-places-rows.md), D271), with no box and no
  line that only the view Change shows. It has each key, except the optional
  ones of a picture that has no such value.
- **`change`** is the picture of the view Change. It is there only when it is
  another picture. **`full`** is the picture with each helper, and its
  `change` is the one of the view Change.
- **A value that is not there** in `change` or in `full` is the one of the
  picture of the level. In `full.change` it is the one of `full`.
- **A name** is the position of the part in `now.parts`, counted from 0. A
  name that is not a part of now (a folder, a file, a removed part) is its
  text.
- **A box** is complete the first time. A number is the box with this
  position in the list of the boxes of this level that are not a number, in
  the order of the document: the level, `change`, `full`, `full.change`.
  `[n, x, y]` is the box `n` at another place.
- **A line** has the same rule for a number. `direct` is the position in
  `now.relations` of the relation from `from` to `to`, or null when the line
  has none; it is null for a removed line, because its relations are of the
  compared map, which the snapshot does not hold
  ([The map of a level](/spec/12b-page-map.md), "The line"). The relations
  behind a line are not in the snapshot: the page never reads them (D162).
  `insideCount` is the one of [07b](/spec/07b-core-levels.md); for a removed
  line it counts the relations of the compared map.
- **`kind`** is the direction of the arrow (0 up, 1 right, 2 down, 3 left),
  with 4 for a quiet line, 8 for a removed line and 16 for an approximate
  one.
- **The route** `path` is the text of 08b, with the steps after the first
  point relative to the point before, and with no space that a browser does
  not need: `M420 504h210q6 0 6-6v1`. A line that the page never draws has no
  route.
- **A level that cannot be read** gives the page of an error and no half
  picture: a number with no item behind it, or a level with no boxes, no
  lines or no parts. The page reads the levels after the first picture
  ([12g](/spec/12g-page-grounds-tests.md), D1099): a fault in another level
  than the first one then takes the picture away.

A test of the program reads each level of each example back, with its
`-before` example when there is one, and compares it with the places of the
core. This reader is not the one of the page, and is written from this text.

## The map data in the snapshot

`now` and each removed part of `change` have the form of the map data of
[The map data](/spec/02c-map-data.md), in its key order, without the keys
that the page never reads (D162):

| Left out | Where | Size in the page of `example-fleet` |
| --- | --- | --- |
| `kind` | each part: the page reads `role`, `form` and `word` (D214) | not measured: it was in the page before D214 |
| `files` | each part | 7870 bytes |
| `span` | each part | 1860 bytes |
| `place` | `docComment` and `manifestDescription` of a description | 7245 bytes |
| `lastLine` | `docComment` and `manifestDescription` of a description | 1521 bytes |
| `pattern` | each entry point and each page (also an `item` of `change.parts`) | 177 bytes |

So a text of a description is `{ text }`, but `manifestDescription` is
`{ text, file }`, with `file` the name of the file of its place, for
example `Cargo.toml`, so that the card can say where it comes from
(D231). `leftOut` and `notRead` are in `now` as in the map data. An entry point is
`{ interface, label, place }` and a page is `{ label, place }`. The rest of
the snapshot leaves out, in the same way: `behind` of a line of a level
(4658 bytes), `open` (766), `rowCount` (351) and the `row` of each box
(1704) of the places of a level, `tool` (23) and `commit.date` (30). In
all, 26205 bytes of the 285945 of the data. `now.format` stays the format
of the map data, because each key that the snapshot holds has its form
of 02c. The committed map, the cache of the compared map and
`expected/change.json` keep the complete map data.

The keys that the page does not read but a spec needs stay: none. Each
other key of the snapshot is read by the page (12a to 12g, 13a, 13b) or
by the check of `snapshot` and `now.format` (14e, step 5).

## The neighbours on the page

The snapshot holds no `Neighbours`. The page makes the neighbours of a
part S with the rule of [The core: levels](/spec/07b-core-levels.md)
("The neighbours of a part"), from the item of `levels` whose `open` is
the parent of S (null for a part of level 1):

1. The lines of now of that level are its lines with no `removed`.
2. `uses` is one item for each such line (S, B), and `usedBy` one item
   for each such line (A, S), sorted by `part`. The fields `exact`,
   `direct` (through its index) and `insideCount` are those of the line.
3. `indirectUses` and `indirectUsedBy` come from the indirect walk of
   `07b` on the same lines: the parts with a depth of 2 or more. It is
   the walk of the impact view from one part
   ([The core: the impact](/spec/07d-core-impact.md)), which the page
   already has.
4. The open part of a level has the neighbours of its box on the level
   above, as in `07b`.

So the card has the same data as before, and each relation is in the
page one time. The core still gives `Neighbours` to the committed map.

## The encoding

The snapshot is UTF-8 with no byte order mark, with no space and no line
end between the tokens (the compact form of JSON), the keys in the order
of the listings, each key always present, and one LF at the end. The
values have the form of the map data
([The map data](/spec/02c-map-data.md), "Order and form"). The compact
form keeps the page of `example-fleet` small
([The grounds and the tests](/spec/12g-page-grounds-tests.md), "The size
and the speed"). A program that
reads a snapshot (the view) refuses a value of `snapshot` that it does not
know, and a value of `now.format` that it does not know.

These bytes are the snapshot, also the plain text that `share` locks. The
snapshot itself never escapes `<`. Only the embedding of the snapshot in
the data block of an HTML page writes each `<` as `<`
([The interactive page](/spec/12a-interactive-page.md) owns that rule).

Each change of the shape or of the meaning of the snapshot adds 1 to
`snapshot`. A change of the map data adds 1 to `now.format` and also to
`snapshot`.

## The list Parts

`tree` holds the rows of the list "Parts" (D751). `words` are the reasons,
each one time. `rows` are the items of the root folder, in the order of the
page:

- a text is a file;
- a list is a folder: its first item is its text, then come its numbers and
  its items;
- a number after a text is a part, by its position in `now.parts`, then in
  `change.removedParts`. The first number is the part of the row itself, or
  -1 for none; each other one is a row under it. The numbers at the start
  of `rows` are of the row of the repository.

The text of a row is `<word><sign>/<name>`, or only the name when it has no
word and no sign. `<word>` is a position in `words`. `<sign>` is `+` for a
new file, `~` for a changed one, `-` for a removed one, and `?` for a new
one that is in no commit. The name of a folder ends with `/`. A name never
holds another `/`, so the form has one meaning.

```json
{ "words": ["CI", "settings"],
  "rows": [["0/.github/", ["0/workflows/", "0/ci.yml"]],
           ["api/", 0, ["src/", "auth.rs", 1], "1~/Cargo.toml"]] }
```

- The page gives `code.path` to a part whose row is its file.
- A part that `rows` does not name is outside the folder.
- A file of the committed map has no sign: the tool writes it at each
  commit.
- The signs need a compared point, except `?`.

## The key `leaving`

(D780) Only the snapshot of the mode `local` has it, and only when a file is in
no commit: the last key, a list of edits. They make the map that `share`
sends from the map of the page. The button `Share` applies them in their order
before the lock. So the button and the command send the same map, and no rule
is written two times.

```text
[path, value]                       sets the value at the path
[path]                              takes the key out
[path, position, count, [values]]   puts the values in the place of count items
```

`path` is a list of keys and positions from the top of the snapshot. The page
sets `mode`, `start`, `descriptionFiles`, `served` and the names of people
itself, because they can change after the page is made.

## What a snapshot must never hold

The snapshot holds the values above and nothing else. It must never hold:

1. The content of a source file, other than the values that the map data
   itself holds (labels, descriptions, the facts of a data store, the
   labels of entry points and pages).
2. An absolute path. Each path is relative to the root of the repository
   and uses `/`.
3. The name of the user, the name of the computer, the home folder, or an
   environment variable.
4. The name or the e-mail address of an author or a committer of a commit.
5. A remote address of the repository (`git remote`), in any form, because
   such an address can hold a user name or a token. The one exception is
   `codeLinks`: at most two base addresses of the one form
   `https://github.com/<owner>/<name>/blob/<commit>/`, built from two
   checked names, with no user, no token and no other host, only when a
   branch of `origin` contains the commit
   ([The card](/spec/12e-page-card.md) owns the rule).
6. The key of a link, a delete token, or the address of a share service.
7. The name of a file that is in no commit, when no part of the map comes
   from it (D757). The list "Parts" holds the names of the files that are
   in a commit, also of the hidden ones. In the mode `local` it also holds
   the new files that are not ignored, with the sign `?`. So the name of an
   unrelated file that is not committed never leaves the computer.
   **The map that leaves is made from the tree without these files** (D780):
   `share`, `open --out` and the button `Share` give the readers and the core
   the list of files without them. So no path, no count (`1 .php`) and no
   line comes from them, and a folder with only such files is no part.
   Two kinds of new files stay in that tree:
   - the file that a part of code comes from, for example a new class: its
     box has this name. A new file of a package that also has files in a commit
     does not stay. The parts that list their files (the settings, a folder of
     templates, a content folder, a static folder) never count as such;
   - the file by which a reader finds an App (`composer.json`, `package.json`,
     `Cargo.toml`, `go.mod`, `Gemfile`, `pyproject.toml` and others): its name
     is the same in each repository.

   `codeLinks.notCommitted` holds only the paths
   of the places of the map ([The card](/spec/12e-page-card.md), step 5).
8. The message of a commit, in any part. Only the local server gives the
   messages to its page ([36a](/spec/36a-where-and-why.md), D935).

A test checks these rules on the snapshot of each example repository
("Tests").

# The link

A shared link has this form (D88):

```text
https://ikarita.dev/s/<identifier>#k=<key>&<position>
```

| Part | Rule | Who sees it |
| --- | --- | --- |
| `https://ikarita.dev` | the address of the share service | the service |
| `/s/` | "share" (D88) | the service |
| `<identifier>` | the identifier of the share: the service makes it: 128 random bits as base64url with no padding, 22 characters of `A`–`Z`, `a`–`z`, `0`–`9`, `-`, `_` | the service |
| `k=<key>` | the 32 bytes of the key as base64url with no padding: 43 characters of the same alphabet | only the browser |
| `<position>` | the position text, for example `view=impact&open=crate:shop-api&sel=module:shop-api::auth` | only the browser |

- After `#`, `k` is always the first key. The keys of the position follow,
  in the order and the form that
  [The position](/spec/12f-page-position-keys.md) gives. With no
  position (home), the part after `#` is only `k=<key>`.
- A browser never sends the part after `#` to a server (D83). So the key
  and the position never arrive at the service.
- The identifier is the only name of the share. Each share is one item
  with its own identifier (D90).
- Example, with the key of the test vector of
  [Sharing: the lock](/spec/14d-share-lock.md):
  `https://ikarita.dev/s/3q2-7wAAAAC-ASNFZ4mrzQ#k=AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8&view=impact&open=crate:shop-api`

## The address of the service

- The default address is `https://ikarita.dev`. The code defines it in one
  place (D62, D88).
- `ikarita share --service <address>` or the environment variable
  `IKARITA_SHARE_SERVICE` gives a different service (D87). The option wins
  over the variable. An empty variable counts as not set.
- `ikarita open --service <address>` and the same variable give the
  service of the button `Share` of the local page, with the same checks
  and the same normal form (D192). `open` writes the normal form in the
  content policy and in one `<meta>` of a page of the mode `local`, never
  in the snapshot (rule 6 of "What a snapshot must never hold"). With
  `--out`, `open` reads no service: the variable does not apply, and
  `--service` cannot go with `--out`.
- The link has the address of the service that stored the share. The tool
  takes the link from the answer of the service and checks that it starts
  with `<address>/s/` ([Sharing: the commands](/spec/14c-share-commands.md)).

A valid address:

1. is `https://<host>` or `https://<host>:<port>`, with one optional `/` at
   the end, which the tool removes;
2. has no user, no password, no path, no query and no fragment;
3. can be `http://` only when the host is `localhost`, `127.0.0.1` or
   `[::1]`, for a local test of the service.

The tool normalises a valid address: the host is written in lowercase,
and the default port is removed (`:443` with `https`, `:80` with `http`).
So `https://IKARITA.dev:443/` is `https://ikarita.dev`. The tool uses the
normalised address everywhere: in the request, in the check of `url`, in
the local record, in the output and in the local page. A normalised
address has only letters, digits, `.`, `-`, `:`, `/`, `[` and `]`, so it is
safe in HTML and in a content policy. Each other address stops the command
with the message
`ikarita: the address of the share service is not valid: <address>. Use https://<host>, or http://localhost:<port> for a local test.`

# Tests

1. The snapshot of each example repository of
   [The example repositories](/spec/03b-example-repositories.md) holds no
   absolute path (no string that starts with `/` or with a drive letter),
   none of the values of the user and the computer of the test (the user
   name, the host name, the home folder, set to known values for the
   test), no remote address (the test repository has a remote
   `https://user:secret@example.invalid/x.git`; the strings `example.invalid`
   and `secret` must not appear; with a remote
   `git@github.com:example-org/example-shop.git` and a branch of `origin`
   that contains `HEAD`, only the form of `codeLinks` appears), no
   author name or e-mail, and no name of a file that is not committed and
   that the map does not name (rule 7).
2. The same test on the whole page that `open --out` writes.
3. `open --out <file>` and `share` on the same repository at the same
   moment make the same snapshot, except `made` and `mode` (in
   `tests/share/share_link.rs`, against `wrangler dev`).
4. The snapshot inside the page of `open --out` has no space and no line
   end between the tokens, has the keys of the top level in the order of
   the listing; the direct relation of a line of now is the relation of
   `now.relations` at its index, with the ends of the line. The short form
   of the levels holds each picture ("The levels"; `tests/examples/level_lines.rs`).
7. No key of "The map data in the snapshot" is in the snapshot of
   `example-fleet` with `example-fleet-before`, in `now`, in the removed
   parts and in the places of the levels; the change data of
   `example-shop` is `expected/change.json` without those keys (D162).
5. `uncommitted` is false in a clean clone, true after a change to a
   tracked file or a new file that is not ignored, and false after a
   change only under `docs/ikarita/`.
6. Each form of address of "The address of the service": the valid ones
   and the refused ones (`http://example.com`, a path, a user); the
   normalised form of `https://IKARITA.dev:443/` and of
   `http://localhost:80` (`https://ikarita.dev`, `http://localhost`). The
   same for `open --service` and the variable, which `open` checks before
   the repository; the address is in the policy and the `<meta>` of the
   local page and not in its snapshot; the page of `open --out` has no
   service (`tests/commands/open_service.rs`).

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D22, D23 | The two ways to share; The link |
| D53, D89 | The top level (`ages`, `uncommitted`) |
| D62 | The address of the service |
| D8, D80 | The two ways to share; The snapshot; The top level (`compared`) |
| D82 | The two ways to share |
| D83 | The link |
| D84 | The snapshot |
| D87 | The address of the service |
| D88 | The link |
| D89 | The snapshot; The top level |
| D90 | The two ways to share; The link |
| D1096 | The levels |
| D162 | The top level; The levels; The map data in the snapshot |
| D192 | The two ways to share (the button `Share`); The address of the service (`open --service`) |

# Related

- [The share service](/spec/14b-share-service.md)
- [Sharing: the commands](/spec/14c-share-commands.md)
- [Sharing: the lock](/spec/14d-share-lock.md)
- [Sharing: the shared page](/spec/14e-shared-page.md)
- [The map data](/spec/02c-map-data.md)
- [The places: boxes and rows](/spec/08a-places-rows.md)
- [The core: the change](/spec/07c-core-change.md)
- [The core: levels](/spec/07b-core-levels.md)
- [The core: the map data](/spec/07a-core-map.md)
- [The compared point](/spec/13a-compared-point.md)
- [The age of a description](/spec/13b-description-age.md)
- [The interactive page](/spec/12a-interactive-page.md)
- [The card](/spec/12e-page-card.md)
- [The position](/spec/12f-page-position-keys.md)
- [The commands: open, skill, share and hook](/spec/10c-commands-open-skill.md)
- [The example repositories](/spec/03b-example-repositories.md)
