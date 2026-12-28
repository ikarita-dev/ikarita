---
type: Spec
title: "ikarita spec 33j — the first picture of a repository with several Apps"
description: "The first picture of a repository with several Apps: the programs with the way into each one, the libraries with the number of the Apps that use them, the tables and the services below, one line for many relations, the lines that are only on the cards, and the three views."
tags: [ikarita, spec, page, layout]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-28T15:58:59+09:00" }
---

A repository with several Apps opened on closed folders: `crates/`, with a
list of names. The reader had to open each folder to see which App answers a
request, what each one is for, and what they share. The first picture now says
this at once.

The picture needs only the Apps and their relations, so it is the same for each
language that ikarita reads. What a program says about itself is more or less
complete, because each reader finds more or less entry points.

# When a repository gets it

- The repository has two or more Apps, and the first page is not one App in the
  root folder (that App has its own picture, 33a).
- One App or more uses another App, a data store or a service. With no such
  line the picture keeps the closed folders ([20b](/spec/20b-folder-pictures.md)).

# What the reader sees

From the left to the right:

1. **The programs.** An App that answers a request, runs a command or a job, or
   that runs and that no App uses. An arrow at its left says how the work comes in:
   `request`, `command` or `job`. The box has the first sentence of its
   description, and at most three rows: `82 URLs · /crate, /releases …`,
   `7 pages · /dashboard, /login …`, `33 commands · build, cdn …`, `2 jobs`,
   `2 tools`. A page counts one time for each URL, also when two files give it. A
   template (`orders/list.html`) has no URL: it counts by its path, and the row
   says only `26 pages`. The row never counts the rules that found the pages:
   0.1.0-alpha.48 did, and said `1 page` for each number of pages of one rule.
2. **The libraries.** One row for each one, with `7 use it`: the number of the
   Apps that use it.
3. **At the far right, quieter:** each App that uses nothing and that no App
   uses (`crate · no App uses it`), and the folders with no App.

A folder with two Apps or more is a frame around them, with `6 programs · 28
libraries`. When programs and more than three libraries are in one folder, the
libraries have a quiet frame of their own with the head `17 libraries`, and the
folder says only `7 programs`: a joined line ends at this inner frame, and not
in the space beside the rows. An App is never in the frame of another folder: the picture has the
tree of the folders. The programs with the most entry points are first, and the
libraries that the most programs use are first.

**Below: the data stores and the services.** A database names its tables, with
`read`, `written` or `read and written`. A service has the word of what it does
on its line, as in 33f.

**Many services are rows in one frame (D1098).** With more than six lines from
the Apps to the services, a person can not follow each line. Then the services
have one quiet frame, `Services outside · 13`. Each one is a row: its kind, its
name, and at the right who asks it (`web, worker`, or `3 use it`). The service
that the most Apps ask is first. The databases and the content folders keep
their boxes and their lines: "where is the data" is a first question.

A folder shows at most 8 programs and 10 libraries, then `+18 more`. A click
on it shows all of them in the same picture. The libraries are then in one to
eight columns, the number that shows the picture the largest; the 10 first ones
keep their places.

# The map never guesses

- A program with no known URL, command, page or job has no row and no arrow.
- An App with URLs that ikarita can not read says `more are not read`.
- A database with no known tables keeps what the map knows: `package sea-orm`.
- With two databases near an App, its tables have no box, because the code does
  not say which one has them. The word of its lines is then `asks`.

# The lines

- A program has one line to each library that it uses, with `asks`. With more
  than three of them in one folder, it is one line to the frame: `asks 12 of
  28`. The same rule joins the lines from the Apps of one folder to one store.
- Each App has one line to the frame of the services: `calls 8 of 13`. More than
  three libraries of one folder have one line together, from the folder. The
  other end is no part (`services outside`), so no card and no way of Impact
  has it.
- A line passes beside a folder that holds none of its ends.
- **A line from one library to another one is only on the cards.** The head of
  the picture says how many: `90 lines between libraries are on the cards`.
- A selected box shows each of its own lines, also the ones of a joined line.
- Each relation is in the level, also with an App behind `+N more`: the cards
  and Impact have it. A frame has a line with no drawing to each part outside
  that its Apps use, so its card names them (D1097).

# The three views

- **Change.** A changed App that `+N more` would hide takes the place of one
  with no change, and the text says `+18 more, 2 changed` when there are too
  many. A joined line says `asks 12 of 28, 1 changed`. The head says how many
  of the lines between the libraries changed. A frame has the mark of an App
  in it and its border, never its fill: the fill coloured the complete picture.
- **Change shows the joined line alone**, also when its lines are new, and the
  single ones with a selection. A new App says `asks 6 of 17`: the sign `+` says
  that all are new. An App that is gone has one removed line, `asked 2`.
- **The places are the same in the three views.** The boxes below have the order
  of the Apps that use them now, and not of the lines that a view draws. A
  changed library that `+N more` would hide takes the place of the last row with
  no change; the others keep their order. A changed row keeps its words `4 use
  it`. A library that only another App asks more does not come in.
- **Impact.** The walk of [07d](/spec/07d-core-impact.md) goes from App to App,
  and never through a folder: a program does not get a table that only another
  library uses. A selected folder starts the walk at each of its Apps. When
  `+N more` hides a direct neighbour of the selected part, the picture shows
  all of them. The word of a line with no mark is as quiet as the line.
- **Structure.** With a selection, the lines of the part show.

# The other parts of the page

- An address `open=dir:crates` still opens the picture of the folder. An address
  with only `sel=crate:…` stays on the first picture, because it has the App.
- A shared map has the same picture.
- The legend names only what this picture has: no frame around it, no path.

# Limits

- The page keeps its limits: 224 000 bytes of code, 285 000 bytes of data for
  `example-fleet`, and its first picture in less than 300 ms.
- The frame of the services shows each of them: with very many, it is tall.
- The commands of a program are known only for the libraries that a reader
  knows (for example `clap` and `cobra`).
