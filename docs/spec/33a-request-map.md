---
type: Spec
title: "ikarita spec 33a — the map follows the folder tree and the path of a request: what the reader sees"
description: "The new picture of an App: the same folders as on the disk, opened where a request passes (the way in, the code that answers, the data, the pages, the files for the browser), short words on the lines, the list Parts as the complete tree with a reason for each folder with no box, the card of the routes, the settings, and what a change of one file means for the pages."
tags: [ikarita, spec, page, layout, tree]
status: stable
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-27T23:15:00+09:00" }
verified: { by: "human:adusingi", at: "2026-12-24T17:16:40+09:00" }
---

This file is the first of two files. [33b](/spec/33b-request-map-work.md)
has the data, the layout, the releases, the tests and the decisions.

# The problem

A person opened the map of a CakePHP app that they know. The first
picture had three boxes: `src`, `webroot` and MySQL. The person asked:
where is `config`? Where are the templates? Where are the routes?

Each fact of that map was correct. The routes were on the cards of the
controllers, the templates were items of these cards, and `config` was
left out as configuration. But the person did not find them. So the map
failed three of the four questions of the [brief](/brief.md):

| Question | What was missing |
| --- | --- |
| What is the architecture now? | The way in and the pages were not in the picture |
| What changed? | A changed template was only a change of the App |
| What does each part impact? | The map did not say which pages a changed file reaches |

**The tests proved that a fact is correct. No test asked if a person can
find it.** 33b adds that test.

The owner accepted the new picture on 2026-12-24, from a prototype with the
data of a real app.

# The two rules

1. **The map follows the folder tree.** A person sees the same folders,
   with the same names, inside the same folders, as in their editor and
   their file manager. The map can open a folder to show what is in it. It
   never moves a part out of its folder, never renames a folder and never
   makes a folder that is not on the disk.
2. **The first picture of an App follows a request.** It opens the folders
   that a request passes, so a person sees with no click where a request
   comes in, which code answers it, where the data is and which page comes
   back.

Rule 1 wins over rule 2. When the path of a request needs a part of
another folder, the map opens that folder. It does not move the part.

# The stations of a request

A **station** is a part that a request passes. The reader of each language
knows the stations from facts that it reads today.

| Station | What it is | The word on the line to it |
| --- | --- | --- |
| the way in | the file or the folder that gives the routes | `request` |
| the answer | the folder or the file of the code that a route runs | `runs` |
| the data | the folder of the models | `asks` |
| the page | the folder of the templates or the views | `shows` |
| the browser files | the static folder (28a) | `loads scripts` |
| the store | a database, outside the folder | `reads and writes` |

**Built for CakePHP and Laravel** (release B, 33b), and for Axum of Rust in
another form ([33c](/spec/33c-request-map-rust.md)). The other rows of the
next table are the plan. An app of another framework keeps the picture of
08a, with its top folders (below), and the map says that it did not look
for its path of a request (D782).

| App | The way in | The answer | The data | The page | The browser files |
| --- | --- | --- | --- | --- | --- |
| CakePHP | `config/routes.php` | `src/Controller/` | `src/Model/` | `templates/` | `webroot/` |
| Laravel | `routes/` | `app/Http/Controllers/` | `app/Models/` | `resources/views/` | `public/` |
| Symfony | `config/routes.yaml`, or the controllers with route attributes | `src/Controller/` | `src/Entity/`, `src/Repository/` | `templates/` | `public/` |
| Rails | `config/routes.rb` | `app/controllers/` | `app/models/` | `app/views/` | `app/javascript/`, else `app/assets/`, else `public/` ([33f](/spec/33f-request-map-rails.md)) |
| Django | each `urls.py` | `views.py` or `views/` | `models.py` or `models/` | `templates/` | `static/` |
| FastAPI, Flask | the files with routes | the same files | the files with database models | `templates/` | the static folder |
| Next.js, Astro, SvelteKit, Nuxt | the folder of the pages (`app/`, `pages/`, `src/pages/`, `src/routes/`) | the same folder | the files that a page or a route imports and that use a database | the same folder | `public/`, `static/` |
| Go, Rust | the files with routes | the files of the handlers | the parts that use the database | the templates that the reader knows | the static folder (28a) |

- **One part can be two stations.** In Next.js the folder `app/` is the
  way in, the answer and the page. It is one box, with one line `request`.
- **The line `request` also goes to the plugins** (D1074), and to each other
  large box or open folder beside the way in whose files declare URLs
  ([33b](/spec/33b-request-map-work.md)).
- **A station that the reader does not find is not drawn.** The map never
  shows an empty station and never guesses one from the name of a folder
  only.
- **An App with no request** (a library, a command, a job program) has no
  station. Its picture keeps the places of 08a, and rule 1 still counts. A
  command has the way in `command` when the reader knows its entry point.
- **A repository with several Apps** keeps its first picture of today
  (20a): the Apps and their folders. The picture of 33a shows when the
  person opens one App. With one App only, it is the first picture (D109).

# The picture

```text
           ┌ config/ ─────┐   ┌ src/ ──────────────────┐   ┌ templates/ ─┐
 request → │ routes.php   │ → │ Controller/            │ → │ Orders/     │
           │ schema/      │   │   Auth/   Command/     │   │ element/    │
           │ app.php      │   │   Lib/    View/        │   │ layout/     │
           │ …            │   │ Model/                 │   └──────┬──────┘
           └──────────────┘   └───────────┬────────────┘   ┌──────▼──────┐
                                          ▼                │ webroot/    │
                                       database            └─────────────┘
```

## Which folders are open

- A folder that holds a station, and is not itself a station, is an **open
  frame**: `config/` and `src/` above. For a deeper station each folder
  between is a frame (`app/` and `Http/` of Laravel); a chain of folders
  with one item each is one frame (`app/Http/`), as in the tree.
- The folder of the pages is an open frame, with its folders as rows.
- Each other folder with a box is closed.

## The three sizes of an item

| Size | For |
| --- | --- |
| large box | a station: the kind word, the name, one line of facts, `N inside ›` |
| small box | another folder or file with a box in an open frame: the icon and the name |
| quiet box | a top folder with no station: the icon, the name, and its reason under it (below) |
| row | a file or a folder that needs no box of its own: a file of the settings, a folder of templates |

- **The names end with `/` for a folder**, with the folder icon of the tree.
- **The box of the routes has the green mark `153 URLs ›`** (D892): a click
  opens the list of all routes. A box that opens no such list has no mark.
- **The fact line of a station says numbers that help:** `118 under /admins`,
  `25 files for /admins, 16 files for /`, `27 tables,
  26 entities`. Each number comes from the map data.
- **At most 12 items in one frame**, the stations first. The last row is
  then `+N more`, and a click opens the folder. The folders that call an
  outside service stay before the others, at most four (D776). The number of
  items never hides a top folder.
- **The view Change hides no change** (D794): a changed folder or file that is
  under `+N more` takes the place of the last one with no change, and no other
  box moves. When more changed than fit, the row says `+21 more, 3 changed`.
  A changed file that is a row has the sign `~` in the place of its icon. The
  view Structure and the view Impact do not change.

## The other top folders

**Each folder at the top of the App has a box** (D759, decided by the owner).

- The folders of a request have the frames and the large boxes. Each other
  top folder is a quiet box: the folder icon, the name with `/`, and the
  reason of its row in the list "Parts" (`settings`, `test code`,
  `third-party code`, `CI`). With no reason, the box says how much is in it:
  `12 parts inside` or `152 files` (D773).
- This includes the hidden folders, the test code, the third-party code and
  an empty folder. A chain of single folders is one box: `tests/Feature/`.
- The quiet boxes stand together at the right side of the App, in the order
  of the list. When the picture is then larger on the screen, they stand
  below the first or the last column. No line passes there (D777).
- A click on a quiet box does the same as a click on its row: it selects
  the box, and the card has its reason and its files. A line of a quiet box
  shows only then.
- A quiet box is no part of the map data. The committed map, `check`,
  `describe` and the counts of the footer do not know it (D778).
- It counts for each stack. The picture of an App of another framework and
  the first picture of a repository with several Apps have the quiet boxes
  too. When the only App is not in the root folder, the page opens the App;
  one click on the name of the repository shows the other folders (D774).

## The order

- The way in is at the left, then the answer, then the pages at the right.
  The data is below the answer, the browser files below the pages, and the
  stores below the frame of the App.
- Inside a frame the station is first; the other items have the order of
  the tree. The list at the left always has the order of the tree.
- No line passes behind a box or through a word.

## The head of the frame

`CakePHP app shop · 6 files at the top`. The files at the top are in the
list. No folder is "not drawn" (D759).

## The words on the lines

A line between two stations has the word of the table above. Another line
of the first picture has a word when the fact of its relation gives one:
`sends e-mails`, `loads`, ``reads `content` ``. A line with no known word has
none. The word is never a guess.

**The lines to the settings are hidden** until the person selects the
folder of the settings or one of its files. Almost each file uses a
constant or a setting, so these lines would hide the path of the request.
The same counts for the lines between a small box and a station (D779), and
for the lines of more than three jobs to one box (D775).

# The routes

The way in is a part with a card. The card has all routes in one list:

- grouped by the code that answers, each with its path at the left and the
  page that it shows at the right; `—` means no page;
- a field `Paste or type a URL`: it takes a complete address, a path or a
  part of one, and shows the routes that match;
- a click on a route follows its address ([35a](/spec/35a-follow-one-address.md));
  the name of the file above it selects the file.

The number on the box of the way in counts only the URLs of its own files
([33b](/spec/33b-request-map-work.md), D1071).

The routes also stay on the card of each controller, as today. For an App
whose routes are in many files (Django, FastAPI), the folder that holds
them all has this card.

# The pages

The folder of the templates is a part, and each folder in it is a part.
This changes D578: a view had no box. Each template is a file of its
folder, not a box of its own on the first picture. It stays an item on the
card of the file that shows it.

# The settings

The folder of the settings is a part with its files as rows.

- A row says what the file decides, when the reader knows it: `app.php ·
  chooses MySQL`.
- **The map never shows a value**, only the names of the settings and of
  the variables, and what they choose. It never opens a file `.env`.
- The card of the folder says how many files use each one.

# The browser files

The static folder opens when it holds the App's own scripts. A script is a
file part, also with no `package.json`. A copied library (`*.min.js`, or a
licence of a third party at its start) is no part; the card counts it. This
answers a part of issue #11.

# The list "Parts"

**The list is the file list of the repository, as GitHub shows it** (D750,
decided by the owner on 2026-12-24; [12d](/spec/12d-page-tree-path.md) has
the complete rules).

- Each folder and each file that git knows or that is new, also the hidden
  ones (`.github/`, `.gitignore`); only `.git` is not there. Folders first,
  then files, by the bytes of the name, as on the page of GitHub. A chain
  of folders with one folder each is one row.
- **A folder with no part is in the list, in grey, with its reason:**
  `tests/ · test code`, `vendor/ · third-party code`, `plugins/ · empty`,
  `resources/ · translations`, `bin/ · command line`. The reasons are the
  ones of `leftOut` (D232). A click on such a row opens it in the list, and
  selects its quiet box when it is a top folder (D778).
- The content of a folder of third-party code is not in the list.
- The databases, the services and the jobs are not on the disk. They stand
  below the tree, under `Outside the folder`.
- No message and no date of a commit: only the names and the order.
- The selection works in the two directions, as today.

This changes D167: the list showed the parts with their folders. Now it
shows the folders with their parts.

# What a change means

A changed template or a changed setting is a change of its own folder, not
of the App. The card of a changed file says:

- **What changed:** the file, and how many files include it;
- **Addresses to check** (D792): each route that uses the file, with its
  address and the page that it shows (`—` is no page; in an app where the
  map knows no page, the list does not have this column), by the code that
  answers it. The way goes from the file to the templates that include it,
  to the methods that show them or use it, to the routes. The first 16
  addresses show, then `+N more`, then the approximate ones in one closed row (below). The title, the
  numbers on the boxes and `N` count paths: GET and POST of one path that run
  different code have two rows, together, and are one address (D939).

In the view Change, only the files that changed count (D924). The place of a
part can be another file: a Go package has one of its files as its place.

One line says what the routes use: `Each of these routes uses loans.php.`,
for a folder with more changed files `one of the 3 changed files`. A file
that no route reaches has the line `The map found no route that uses it.`

**The approximate addresses are in one closed row at the end** (D956), for
each language: `+12 approximate: the code does not say it for sure`. A route
in it can use the file, but the code does not prove it.

- The title, the numbers on the boxes and the rows of a folder count the exact
  addresses only. The number of the row counts its own addresses. An address that
  is also exact is not in it.
- With no exact address, the row is open and the line above it is `The map found
  no route that uses it for sure.` The title and the box say `12 approximate`,
  because a box with no number looks as if nothing uses the part.
- The row has its first 16 addresses, then `+N more`.

**What the list can miss** (D793) is one quiet sentence at its end, for a
table, a model or another class: `An address that uses it only through an
association of another table is not in this list.` (CakePHP, when the app has
associations), or `through a relation of another model, an event, a queue or
a facade` (Laravel; with no relation in the app, without the first words).
Templates and the code that answers a route have no such sentence.

**Before a change** the view Impact has the same section for the selected
file or folder: "What breaks if I change this?"

**The numbers on the boxes** (D790): `~ changed` and `16 of 153 routes`. In
the two views the changed or the selected box has the number of its routes,
and each marked box of the code that answers and of the pages has the number
of these routes that go through it. An open folder and each other box have
none. Beside a wide button of a large box the number is short
(`208 routes`). A number that does not fit does not show; the card has it.

**What the map does not follow** (D788): a relation from one table or model
to another one; a facade, an event or a queue of Laravel; a method that only
the template calls (then the route is approximate); a call by a name that is
no fixed text. A page that such a way shows is not in the list.

An app of another framework whose routes the map knows has one sentence in
the view Impact: `The map does not know the addresses for this framework
yet.` A library, a command line tool and a part that has routes itself have
none.

# One level deeper

The picture of an open folder keeps the two rules. The parts outside it
show their complete path (`templates/Admins/`). The words of the lines are on
the card (D781); for a Next.js app they are on the lines too
([33i](/spec/33i-inside-a-folder.md), D1079). The size of the picture does not change when a card opens (D331).

# What the map did not look for

One general entry says that the map looks for the path of a request only in
Axum of Rust, CakePHP, Laravel, Rails, Next.js and the Go routers of [33e](/spec/33e-request-map-go.md) (D782, D889, D920): `the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux`.
The entries of today stay.

# Related

- [33b: the work](/spec/33b-request-map-work.md)
- [The folder map](/spec/20a-folder-map.md)
- [The tree and the path](/spec/12d-page-tree-path.md)
- [Content folders and static folders](/spec/28a-content-and-static-folders.md)
- [The routes and the views of PHP](/spec/31e-php-routes-views.md)
