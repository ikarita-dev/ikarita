---
type: Spec
title: "ikarita spec 33i — the inside of a folder tells the flow"
description: "The picture of an open folder of an App: who asks it, its files as rows with their URLs and what each one does, only the files outside that it uses, the tables and the services, the words on the lines, the limits of each number, and what the first version does not do yet."
tags: [ikarita, spec, page, layout]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-31T23:00:22+09:00" }
---

The first picture of an App says how a request passes. A click on a folder in
it opened a picture that said almost nothing: large boxes, `lib/` as one closed
box, the database as a name, and lines with no word. This picture now answers
the same questions as the first one, for one folder.

**The stacks with this picture: Next.js, Rails** (an app and an engine)**,
CakePHP, Rust, Go, Laravel, and Python with FastAPI or Django**. Each other stack
keeps the picture that it had.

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
   `reads 2 tables`), and the first sentence of its description. A folder with
   more than 12 parts has another order: see "A full folder".
3. **What the folder uses.** Each folder outside shows only the files that this
   folder uses, with what each one does, and `3 of 6 used here`.
4. **Below: the tables and the services.** The database names the tables that
   the folder asks, with `read`, `written` or `read and written`, and `3 of 6
   tables`. The number is for all files of the folder and of the folders in it,
   also the ones with no row.

The picture must fit a screen, so the text stays large. The tables and the
services leave their place below when the picture is at least 5 % larger then:

- below the open folder, beside a tall column of files at the right;
- at the right, or below the files at the right, when there is room.

The path above a small folder starts at the left border when it is longer than
the picture.

A row that says nothing new has no words. The map never guesses: a word is
there only when a fact of a reader says it.

# Rails

The rules are the same. These facts are different:

- A page of a controller is a template and has no URL. The row says the URLs of
  the routes: `GET /cabinet`, or the shortest path of many ones, `/comments +23`.
- `config/routes.rb` has its own box at the left, with `181 URLs`. A file with
  the routes of more than four files has one line `runs`, to their folder.
- **The tables come from the models** (33f). The row of a model says
  `table stories`. The map does not know which code reads and which code writes
  a table, so the database shows only the names. A folder that uses a model asks
  its table: the card says `through app/models/story.rb`. An association
  between two models does not count.
- All models of one folder have one line to the database, from the folder:
  `reads and writes`, as in the first picture.
- A folder of templates has no part for each file. Its row counts the files.
- The tasks that start by time stand below, with the services. In each stack after
  Rails they stand at the left ("The schedules").

All kinds of folders of a Rails app have this picture: controllers, models,
jobs, mailers, helpers, templates, `config/`, `lib/`, and the browser code.

# CakePHP

The rules are the ones of Next.js and Rails. These facts are different (D1175):

- `config/routes.php` has its own box at the left, with `76 URLs`, the arrow
  `request` and the line `runs`. When `config/` itself is open, the arrow goes to
  the row `routes.php`. The class of a plugin with routes says `has routes`, and
  has the arrow too: no reader says how many.
- A row says the shortest path that the map knows completely, and what the file
  asks: `/carts/detail/* +24 · reads 4 tables`. The map knows what the code of
  CakePHP reads and writes (33a), so the database says `read`, `written` or
  `read and written`.
- The class of a table says `table carts`, also when the map knows what its code
  asks: `table carts · reads 12 tables`. When no code asks it for this folder,
  the database shows only its name. All classes of one folder have one line to
  the database.
- **A file asks the database only when its code opens a table or asks one**
  (D1176): a class of a table, `TableRegistry`, `getTableLocator`, `fetchTable`,
  `ConnectionManager`, or a call of a query such as `find` or `saveOrFail`. An
  entity, a rule or a behavior that only names a type of the ORM has no word and
  no line. Its card has the relation.
- **The folder with the tables is first and open** (D1176). A folder beside it
  whose files say nothing is one closed row: `Entity/ · 26 files`. When there is
  little room, the open folder has fewer rows, and the ones that say the most.
- **A class that other table classes extend is no table** (D1176), when it writes
  no name of a table and no other code asks it: `BaseTable` has no table `base`.
- **Each picture of an App has the same number of tables**, or says `n of m`. A
  table of a package that the code asks counts in it, with no class in the code.
- Each folder of templates is a part, so a controller has a line `shows` to its
  own folder.

A CakePHP app has large folders, and many of them ask each other. So a line and
a word are there only when they say something new:

- **One word is enough for the lines that run together** to one box, and to one
  database. The line of the folder itself has it first.
- **A row with a line to the database or to a service says it**, for example
  `/cron · asks the database`, and the line has no word. A row that does not say
  it has no line of its own: the line starts at the folder.
- **The few lines against the flow are one line.** When 12 files of a closed box
  use the folder, and three files of the folder use the box, the three have one
  line, from the folder. The card has each of them.
- More than four rows with a line to one database have one line, from the folder.
- A row shows only the words that have room beside its name.

These rules are for each stack after Rails. Next.js and Rails keep their
pictures.

A folder of templates whose number the map does not know says no number.

# Rust

A Rust app has this picture for each folder of a crate that a request passes,
with the rules for joined lines (D1175). The routes are where the code has them,
so the picture starts there:

- **The way in is at the left** when the routes are in a file outside:
  `lib.rs`, `12 URLs in 11 files`. When the folder has its routes in its own
  files, the arrow `request` goes to these rows. When the first row has the
  arrow, the column at the left starts one row lower, so the arrow is straight.
- **The own file of a folder is a row**: `mod.rs`, or `store.rs` beside `store/`.
  Its card and its place in Impact are the ones of a file.
- **Another crate of the workspace** is one row at the right: `passcode/`,
  `crate · 1 file`. With more than 8 of them, the folder that holds them is one
  box with the 6 crates that the most rows use, and `+N more`.
- **A type or an error that the code only names asks nothing** (D1176, D1178):
  `sqlx::Error`, `lapin::Error`. A pool or a connection alone asks nothing too.
  This rule is also in the first picture. The card keeps the relation.
- **The numbers of the head** (D1179). An address with two methods counts one
  time. The head says no number of tables when the box of the database is in the
  picture: that box also counts the tables that the folder asks through other
  files. When the map does not read all routes of the app, the head says it:
  `3 URLs, some can be missing`. The map does not know in which folder they are.
- **The two sides leave the folder large** (D1177). When the column at the right
  makes the picture smaller than about 65 %, its folders become one row each, the
  last one first, and the first one stays open. When the column at the left is
  higher than the rest needs, all its folders become one row, the one with the
  most files first: `bikes/`, `3 files use it`. With more than 4 closed folders
  that use several rows, each one has one line, to the open folder.

**What keeps the old picture:** a folder that only holds crates, such as
`crates/` (it is no code of one app, and its boxes are the crates), and a library
that no request passes.

# Go

A package of a Go module has this picture, with the rules for joined lines
(D1175), when the module has the picture of [33e](/spec/33e-request-map-go.md)
(D1180). A package is one part of the map, but the reader of the map asks about
its files. So the picture has a row for each file of the package, and the map
data has no new part: the card of a file is the one of a file, and the card of
the package names packages.

- **The way in is at the left, or a row.** The file with the routes is first. When
  it answers in other files, it says `12 URLs in 5 files`, and each other file
  says `answers 2 URLs`.
- **The packages in the package** are rows below its files, one row for each.
- **The packages outside are in a box for each folder at the top**: `modules/`,
  `83 packages used here`. The number is what this package uses, and not what the
  folder has. A closed folder says what it has: `has 7 files`, `has 2 URLs`.
  When all files of a folder are used, the box says `1 of 1 used here`.
- **Many packages that use this one** are rows of their folder, and one box for
  the others: `internal/`, `5 more packages use it`.
- **The files that ask a database come first** at the right, one for each
  database, and each database that the package reaches has its box. A file whose
  own package opens the driver says `package asks SQLite` (D1181): an import in Go
  is for the package, and another file of it can have it.
- **A package that only helps the tests** is a closed row, and what only it uses is
  not in the picture (D1182, [33e](/spec/33e-request-map-go.md)).
- **When the map does not read the routes of a file**, the file and the head say
  `URLs are not read` (D1183). When it reads some of them, the head says
  `3 URLs, some can be missing`.
- **A word stands only beside its own line** (D1184). When there is no such place,
  the line has no word, and the card has the relation.

**What keeps the old picture:** a Go module with no route that the map reads,
and a folder that only holds packages.

# Laravel

A Laravel app has this picture with the rules of CakePHP: the joined lines
(D1175), a file that asks the database (D1176), and what the code reads and
writes. These facts are different (D1188):

- `routes/` has its own box at the left: `58 URLs`, `201 URLs, 189 of them under
  /api`.
- **The folder of the Eloquent models is first and open.** The row of a model says
  `table articles`, also when `#[Table('…')]` or `$table` gives the name. A cast,
  an enum or an interface that only names a model asks nothing.
- **The components of Livewire answer beside the controllers** (D1189): their
  folder has the line `runs` from the routes that name one, the line `shows` from
  the pages that hold one, and `asks` to the models. The row of a component says
  its URL, and what it reads and writes, also when only a page shows it.
- A file with nothing else to say has the page that it shows (`shows
  likes.blade.php`), the name of its command, or how many files use or extend it.
- Two methods of one address in two controllers are one URL, as in `routes/`. It
  is the same in CakePHP.

# Python

An app of FastAPI or of Django has this picture with the rules of CakePHP and
Laravel. These facts are different (D1191):

- **The request comes in where the first picture says it.** In Django this is the
  file `urls.py` of the project, in FastAPI the file whose app a program starts.
  Such a file stands at the left, or it is the first row when it is in the open
  folder. A `urls.py` below it has the line `runs`, and a file that only builds a
  router is code of the folder.
- Django includes a list of routes by its name in a text, `include("clinic.bills.urls")`.
  So this line `runs` is dashed.
- **A model says its table**: `table bills_bill`. A serializer, a form or a type of
  the database that a file only names asks nothing. A type of a connection in a
  parameter is a use: FastAPI gives the connection there.
- **The number of tables is the one of the first picture.** When the settings do not
  say which database it is, the tables have no box, and the head of the folder has
  their number.
- **The head of a folder counts its own URLs**, and the row of its `urls.py` has the
  full number. In babybuddy, the head of `babybuddy/` says `14 URLs`, and its
  `urls.py` says `145 URLs` with the ones of the other folders. Both are true.
- In a full folder that has many lines to the database, one line from the frame
  stands for them.
- An App of Flask or of another framework, and an App with no route, keep the
  picture that they had.

# The schedules

A schedule starts work in the folder: its arrow goes into it. So it is who asks,
and in each stack after Rails its place is at the left, below `request` (D1192).
The same is true for a cron job and a consumer of a queue.

- Up to three of one kind have a row each, with the kind at the end: `check-payments`,
  `Celery schedule`. The line says `starts`, and goes to the row of the code.
- **More than three of one kind are one quiet frame**: `Celery schedules · 11 start
  work here`, five rows and `+6 more`, with one line to the folder. A click on a row
  gives the card with its time and its code. `+6 more` shows each of them in the
  picture.
- One hidden schedule is no `+1 more`: it has its row.
- A schedule that a commit removed stands below the folder in the view Change, also
  when the others are in one frame.

# The place of the database, and the number of a folder

These two rules are for each stack after Rails (D1190):

- **A database with most of its lines from the boxes at the right** stands at the
  right end of its row. Before, these lines passed through the open folder, and
  their words looked like words of its files. A database with no box beside it
  keeps its place.
- **A closed folder outside says what it has**: `config/`, `has 31 files`. The
  number that the open folder uses is `6 files used here` or `3 of 5 used here`.

# A full folder

A person who opens a folder with 81 files finds the rows of the first picture
again. The order of the rows is:

1. the rows that the first picture has for this folder, with the same words;
2. the files and the folders with a URL;
3. the files with a word, the ones that ask the most tables and services first,
   then the ones that the most files use;
4. the folders in it: the ones with the most files that ask a table or a
   service first, then the ones that the most files use;
5. the files with no word. A row says `14 files use it` when it says nothing
   else.

A row with no word is never before a row with one.

A click on the last row, `+18 more`, shows the picture with each file. This
picture also shows when a person selects a file that has no row, for example in
the list, and in the view Impact for a neighbour that has no row. It can have
some hundred quiet lines: there, one of them can pass over another one.

In this picture the rows are in columns, so a person can read them:

- The rows of the short picture keep their places and their order, at the top of
  the first column. The others come below them and in the next columns.
- There are one to eight columns: the number that shows the picture the largest
  on a screen of 1440 × 900. A folder of 81 files has four.
- A row that the short picture does not have shows its name and its word. Its
  description is on its card.
- A row that a commit removed is the last one, so no other row moves for it.

# The tables and the services of all files

- The map follows the sure steps from each function of the folder. A table or a
  service that such a step asks belongs to the folder, also when a file outside
  asks it.
- The line comes from the row of the file when it is in the picture, else from
  the frame around it. Many rows of one folder outside have one line to the
  database, from their folder.
- The card of the database has the section `Tables asked from here`: each
  table, with `through db/customers.ts` or `through other files` when no file
  of the folder asks it itself. The section is there when the box does not name
  all tables or when a table comes through another file. The picture never says
  `through`.
- The files outside that ask no table of their own, for example the one that
  opens the connection, have no box when the file of the folder says its
  tables itself. Nothing is lost: see "What the picture does not draw".
- A box at the left has only its lines to the folder: what it asks for itself is
  not about this folder.

# What the picture does not draw

The picture leaves out boxes and joins lines, but the reader also asks what a
change can break. So each relation of the folder is in the level (D1097):

- For each file outside that a file of the folder uses, or that uses one,
  there is a line with the exact file, also when it has no box or when only
  its folder has one. The line is quiet, and with no box it has no route.
- The end in the folder is the row of the file, and also the part directly in
  the folder that holds it: the card of a closed folder names the same files.
- **The card** names the exact files in `Uses` and `Used by`, and not the
  folder that stands for them.
- **Impact** counts each file one time. A folder that stands for its files has
  their mark when they have no box, and is not counted. No way goes through
  such a folder: two files in it can have nothing to do with each other. When
  a person selects such a folder, the walk starts at its files too
  ([07d](/spec/07d-core-impact.md)).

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
| files outside in all | 14; fewer with more than six folders outside, so the picture is not too tall | the folder is one box |
| lines of a request or `runs`, one for each row | 4 | one line to the folder |
| lines of the rows to one database or to one closed box | 6 | one line from the folder |
| names of tables on the database | 8 | `+N more`, and all of them on the card |
| services that only files outside ask | 8 with the other ones | `N more outside, in the list` |
| lines of one box outside to the rows, and of the rows of one folder outside to a database | 4 | one line to or from the folder |

The files that the code only names count in `used here` and in `+N more`.

# The view Change

A changed file that `+N more` hides takes the place of the last row with no
change (33a, D794). When more files changed than fit, the row says it: `+9 more,
2 changed`. It is the same for the files of a folder outside. A changed job or
service that is only in the list also takes the place of one with no change, and
the head says the ones that do not fit: `7 more outside, in the list, 4
changed`.

# The way of an address

A click on an address stays on the open folder when its picture has each step of
the way (35a): the box of each file, or `+N more` of the open folder, and each table
and service. Else the way shows on the first picture, as before. The address of
the page keeps the open folder. A file says only the tables that it asks itself.

# The data

- `with_inside` of the core makes the picture from the map, the steps and the
  tables of the readers. The page only draws it (D91).
- A new fact `schemas` of a reader says where the code defines a table and
  asks nothing.
- The drawing is the one of the first picture ([33b](/spec/33b-request-map-work.md)).
  Its lines look near their second box first. A quiet line that needs more than
  400 steps of the search takes a good route, and not the best one: the pictures
  of a repository with 1 600 folders are ready in about half a second.

# What the first version does not do yet

- The other stacks: Symfony, Flask and plain TypeScript. Sinatra and other Ruby
  programs keep the old picture too.
- The file of the routes of a CakePHP plugin (`plugins/Admin/config/routes.php`)
  is no part of the map, so the arrow `request` goes to the frame of the plugin.
  A repository that has only plugins keeps the old picture.
- In a folder with many files that ask each other, some lines still cross, for
  example between the services of a large app.
- A file of a Rust app that has only `diesel::prelude::*`, in an app with
  `diesel-async`, does not say that it asks the database: a file of models has
  the same line and asks nothing.
- In a Go app, the line `request` can go around the rows when the file with the
  routes is not the first row, lines cross in a package with many files that use
  each other, and the lines to three databases are near each other.
- The words `read` and `written` come from the code that a request reaches. A
  write that only another command does, for example a program that fills the
  database, does not show there.
- For Laravel, the same is true for an artisan command, a job of the queue and a
  program that fills the database.
- The components of Livewire have the way only in `app/Livewire` and
  `app/Http/Livewire`. The map does not read another folder in
  `config/livewire.php`.
- In a folder of a large Laravel app that uses 15 or more folders, many lines
  cross.
- In Python, the picture does not have what the first one does not have: the tables
  that the middleware, a template or a package of Django uses
  ([33m](/spec/33m-request-map-python-django.md)).
- The code behind GraphQL is not followed. In saleor, a folder below `graphql/`
  shows only which files use which.
- In a full folder, no line shows between the rows, also when a file uses another
  one: the card has it. It is the same in each stack.
- When a folder uses many others, for example `saleor/graphql/order/`, the column at
  the right is long and the picture is small.
- The names of three schedules make a small folder wide. In Laravel.io, `Console/` is
  63 % of its size on a normal screen, and it was 89 % with the schedules below.
- A folder outside that a commit removed has no box in the view Change.

# The tests

- The core: each rule of the places for 1, 12 and 200 folders, the words, the
  callers, and a removed file; the order of a full folder, the tables of its
  files with no row, a changed file behind `+N more`, and a changed job with no
  box.
- The browser: the list of the tables on the card, `Follow` on the open folder,
  and `Follow` with a step that is not in it.
- The core for CakePHP: the way in, the words of a row with a line to the
  database, one line for the tables, the lines against the flow, and the class of
  a plugin.
- The browser for CakePHP: the folder of the controllers in the three views,
  `Follow`, the tables on the card, and the arrow `request`.
- The examples for Rust: one crate with many folders that use each other, and one
  that uses 9 crates: the rows and the lines at the left, the head, the box for
  the crates, and the errors in the first picture.
- The browser for Rust: a click on each box of each picture of five examples, in
  Structure and in Impact, stops no page.
- The examples for Go: a package that reaches three databases, a router type of
  the app, a helper of the tests, and a package that 20 others use.
- The browser for Go: the databases in the three views, the words for the routes
  that are not read, and a click on each box of each picture of two examples.
- The example for Laravel with Livewire: the lines `runs`, `shows` and `asks` of
  the components in the first picture, and the tables of a component that only a
  page shows.
- The browser for Laravel: the folder of the controllers in the three views,
  `Follow`, the tables on the card, and the components in both pictures.
- The example for Django: a request goes from `urls.py` to the views, three schedules
  are rows, and seven are one frame with `+2 more`.
- The browser for Python: the folder of a Django app in the three views, `Follow` to
  the table that an address writes, and a click on `+2 more`.
- All examples of all stacks: each end of each line has a box or a name.
- The examples of a Next.js app, of a Rails app, of the CakePHP apps, of the
  Rust apps, of the Go apps, of the Laravel apps and of the
  Python apps have the new places.
