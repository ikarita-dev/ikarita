---
type: Spec
title: "ikarita v0 spec — the map data"
description: "Specifies the exact JSON format of the map data: each object and field, the order of keys and lists, the encoding, the version field, and one complete example."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-25T21:08:00+09:00" }
---

This file is the third of five files on the model of ikarita v0. It
specifies the map data: the one JSON document that holds the model, byte
by byte. The meaning of each value and the rules of sameness are in
[The parts](/spec/02a-parts.md) and
[The content of a part](/spec/02b-part-content.md). The map data is what
`--json` prints and what a snapshot holds. The committed map is markdown
([The committed map](/spec/09a-committed-map.md)).

# The map data

The map data is one JSON document.

```text
Map  { format, parts: [Part], relations: [Relation], notLookedFor: [NotLookedFor],
       leftOut: [LeftOut], notRead: [NotRead] }
Part { name, kind, role, form, word, label, parent, outputs,
       description, facts, tags, entryPoints, pages, code, span, files }
```

| Object | Field | Type | Null or empty |
| --- | --- | --- | --- |
| Map | `format` | integer, `2` | never |
| Map | `parts` | list of Part | can be empty |
| Map | `relations` | list of Relation | can be empty |
| Map | `notLookedFor` | list of NotLookedFor | never empty |
| Map | `leftOut` | list of LeftOut | can be empty |
| Map | `notRead` | list of NotRead | can be empty |
| Part | `name` | string, the stable name | never |
| Part | `kind` | string, a machine value of a kind | never |
| Part | `role` | string: `app`, `inside`, `data`, `outside` or `job` | never |
| Part | `form` | string: `plain` or `cut` | never |
| Part | `word` | string, the word of the language | never |
| Part | `label` | string | never |
| Part | `parent` | string, a stable name | null on level 1 |
| Part | `outputs` | list of strings | empty when no output |
| Part | `description` | Description | null when none |
| Part | `facts` | list of Fact | empty for a code part |
| Part | `tags` | list of strings | can be empty |
| Part | `entryPoints` | list of EntryPoint | can be empty |
| Part | `pages` | list of Page | can be empty |
| Part | `code` | Place | never |
| Part | `span` | Span | null, except for a module written inside a file (D118) |
| Part | `files` | list of strings (paths) | can be empty |
| Description | `summary` | string | never |
| Description | `descriptionFile` | `{ text, by, at, commit, codeChanged }` | null when the part has no entry in a description file (29a, D548); `by`, `at` and `commit` can be null |
| Description | `docComment`, `manifestDescription` | Text | null when none; not both null when `descriptionFile` is null. `manifestDescription` is the `description` of a manifest (`Cargo.toml`, `package.json`); `place.path` names the file (D231) |
| Text | `text` | string | never empty |
| Text | `place` | Place | never |
| Text | `lastLine` | integer from 1, not less than `place.line` | never |
| Fact | `name`, `value` | string | never |
| EntryPoint | `interface`, `label`, `pattern` | string | never |
| EntryPoint, Page | `place` | Place | never |
| Page | `label`, `pattern` | string | never |
| Relation | `from`, `to` | string, a stable name | never |
| Relation | `exact` | boolean | never |
| Relation | `found` | list of Found | never empty |
| Found | `fact` | string | never |
| Found | `place` | Place | never |
| Found | `name` | string, a binding name or a served folder | null, except for the facts `binding`, `served-folder` and `served-folder-above` |
| Place | `path`; `line` | string; integer from 1 | never; `line` is null for a whole file |
| Span | `path`; `firstLine`, `lastLine` | string; integers from 1 | never |
| NotLookedFor | `text`; `place` | string; Place | never; `place` is null when not about one place |
| LeftOut | `app`; `reason`; `files` | a stable name of a part with the role `app`; string: `tests`, `benchmarks`, `examples`, `stories`, `scripts`, `helpers`, `configuration`, `generated`, `built`, `types`, `minified` or `third-party`; integer from 1 | never |
| NotRead | `language`; `files` | string; integer from 1 | never |

## The files left out and the languages not read

- `leftOut` gives, for each App and each reason, the number of its files
  that the map leaves out (19b, "The quiet line"; D203, D232). A reader
  gives the numbers of its Apps. A file of no App is not counted.
- `notRead` gives each language that the tool found and no reader reads,
  with its number of files (D209, D230). The core counts the files of the
  tree by their extension with one fixed table, and leaves out each file
  in a skipped path (03a). Shell, Python, Vue, Svelte and Astro are
  examples. The page shows the list on the first picture, and the README
  of the committed map in the section `Languages that the map cannot
  read`, only when the list has an item.

## Order and form

- The keys of each object are in the order of its listing: `Map` and
  `Part` above; `Place`, `Span` and `Fact` in
  [The parts](/spec/02a-parts.md); `EntryPoint`, `Page`, `Description`,
  `Text`, `Relation`, `Found` and `NotLookedFor` in
  [The content of a part](/spec/02b-part-content.md); `LeftOut` and
  `NotRead` in the listing above. Each key is always
  present, also when its value is null or an empty list. Two keys are the
  exception (D770): `stations` of a part, a list of `way-in`, `answer`,
  `data`, `page` and `browser` after `files`, and `page` of an entry point.
  They are there only with a value, so the map of an app with no request
  does not grow.
- `parts` is sorted by `name`, `relations` by `from` then `to`, `leftOut`
  by `app` then by `reason` in the order of its values, `notRead` by
  `language` in byte order. The other
  lists have the order that their section gives. "Byte order" is the order
  of the UTF-8 bytes. Each name in `parent`, `from` and `to` is the name of
  a part in `parts`.
- The encoding is UTF-8 with no byte order mark. The text is indented with
  two spaces for each level, with one key or one item on each line. An
  empty list is `[]`. After `:` there is one space. Each line ends with LF
  (never CR LF), and the document ends with one LF (D69, D72).
- In a string, only `"`, `\` and the control characters U+0000 to U+001F
  are escaped: `\"`, `\\`, `\n`, `\t`, `\r`, `\b`, `\f`, and `\u00XX`
  with lowercase hexadecimal digits for the others. `/` and each other
  character are written as they are.
- Numbers are integers, with no sign, no fraction and no exponent.

## The version field

`format` is `2`; from the path of a request for Next.js it is `10`, for the facts `calls-route` and `calls-action` of a relation and the fact `runs-in` of a part ([33g](/spec/33g-request-map-nextjs.md), D914); from the path of a request (33a) it is `9`, for the key `stations` of a part, the key `page` of an entry point, the fact `urls`, and the facts `runs-route`, `shows-page`, `includes-template`, `loads-script`, `uses-setting` and `sends-mail` of a relation ([33b](/spec/33b-request-map-work.md), D770); from the PHP reader (release A of issue 9) it is `8`, for the fact `class-name` of a relation and the fact `default-of` of a database engine ([31d](/spec/31d-php-examples.md), D575); from the content folders and the static folders it is `6`, for the fact `reads-folder` of a relation and the facts `files`, `folders`, `shown-at` and `served-at` of a part ([28a](/spec/28a-content-and-static-folders.md), D543); from the Ruby reader (release A of issue 8) it is `5`, for the fact `constant` of a relation ([27d](/spec/27d-ruby-examples.md), "The data", D412); from `0.1.0-alpha.8` it is `4`, for the facts `address`
and `calls` of a relation and the fact `host` of a part
([22d](/spec/22d-addresses-view.md), "The data", D316); from `0.1.0-alpha.7` it is `3`, for the facts `package`,
`consumes` and `runs` of a relation and the new names of facts
([21d](/spec/21d-services-view.md), "The data", D285). Format 1, of 0.1.0-alpha.2 to 0.1.0-alpha.4, had no `role`,
`form` and `word`, and `kind` was a closed list (D214). A new kind does not change
`format`, because the list of kinds is open. Each change of the shape or of the meaning of the
map data (a new, removed or renamed field, a new value of a closed list, a
new rule of order) adds 1 to `format`. A program that reads map data (for
example the view of the share service, D84) refuses a value of `format`
that it does not know, with a clear message. The committed map is markdown,
so a new `format` does not by itself change the committed map.

## Example

[The map data: an example](/spec/02e-map-data-example.md) gives valid map
data of a part of `example-shop`, byte for byte.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D69, D72 | Order and form |
| D84, D214 | The version field |
| D118 | The map data (`span`) |

# Related

- [The parts](/spec/02a-parts.md)
- [The content of a part](/spec/02b-part-content.md)
- [The map data: an example](/spec/02e-map-data-example.md)
- [The commands: the common rules](/spec/10a-commands.md)
- [Sharing: the snapshot and the link](/spec/14a-sharing.md)
