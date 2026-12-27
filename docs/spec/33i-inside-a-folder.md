---
type: Spec
title: "ikarita spec 33i — the inside of a folder tells the flow"
description: "The picture of an open folder of an App: who asks it, its files as rows with their URLs and what each one does, only the files outside that it uses, the tables and the services, the words on the lines, the limits of each number, and what the first version does not do yet."
tags: [ikarita, spec, page, layout]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-27T23:15:00+09:00" }
---

The first picture of an App says how a request passes. A click on a folder in
it opened a picture that said almost nothing: large boxes, `lib/` as one closed
box, the database as a name, and lines with no word. This picture now answers
the same questions as the first one, for one folder.

**The first version is for a Next.js app.** Each other stack keeps the picture
that it had, until the order of work below reaches it.

# What the reader sees

From the left to the right:

1. **Who asks the folder.** The code before the routes (`proxy.ts`), with the
   arrow `request` and the lines `runs`. Then each folder with files that use
   the open one: at most four files show as rows, with `4 of 17 use it`; more
   files are one box, `14 files use it`.
2. **The folder.** Its files are rows, in the order of the flow: a file with a
   URL, then the files that it uses. The folders in it are last, and open while
   there is room. A row has the name, at most two words about what the file
   does (`/repairs`, `finishRepair`, `on the server`, `runs in the browser`,
   `reads 2 tables`), and the first sentence of its description.
3. **What the folder uses.** Each folder outside shows only the files that this
   folder uses, with what each one does, and `3 of 6 used here`.
4. **Below: the tables and the services.** The database names only the tables
   that the files in the picture ask, with `read`, `written` or `read and
   written`, and `3 of 6 tables`.

A row that says nothing new has no words. The map never guesses: a word is
there only when a fact of a reader says it.

# The words on the lines

The words are the ones of the first picture ([33a](/spec/33a-request-map.md)):
`request`, `runs`, `shows`, `requests`, `asks`, `reads`, `writes`, and the words
of the services. A line to one table has its name. The same word shows one time
for the lines of one row into one folder.

A line is quiet, and shows only with a selected end, when:

- the code only names a type or the schema of a table: no request goes from one
  file to the other;
- its file has no row of its own, and another line says the same;
- the picture has more than 18 lines with no word.

With more than 26 lines, the lines to a folder outside go to its frame and not
to each file. The card keeps the complete lists (D1086).

# The limits

| What | At most | Then |
| --- | --- | --- |
| rows of the open folder | 12 | `+N more` |
| rows of a folder in it | 6 | `+N more` |
| files of one folder outside | 6 | `+N more` |
| files outside in all | 14 | the folder is one box |
| lines of a request or `runs`, one for each row | 4 | one line to the folder |
| names of tables on the database | 8 | `+N more` |

The files that the code only names count in `used here` and in `+N more`.

# The data

- `with_inside` of the core makes the picture from the map, the steps and the
  tables of the readers. The page only draws it (D91).
- A new fact `schemas` of a reader says where the code defines a table and
  asks nothing.
- The drawing is the one of the first picture ([33b](/spec/33b-request-map-work.md)).
  Its lines look near their second box first.

# What the first version does not do yet

- The other stacks: Laravel, CakePHP, Rails, Django, FastAPI, Go, Rust and
  plain TypeScript.
- A table that a file asks through a file that is not in the picture has no
  sign.
- A changed file behind `+N more` has its mark only on its folder and in the
  list.
- `Follow` shows the way of an address on the first picture, not on this one.
- A folder outside that a commit removed has no box in the view Change.

# The tests

- The core: each rule of the places for 1, 12 and 200 folders, the words, the
  callers, and a removed file.
- The examples of a Next.js app have the new places.
