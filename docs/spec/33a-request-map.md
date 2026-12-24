---
type: Spec
title: "ikarita spec 33a — the map follows the folder tree and the path of a request: what the reader sees"
description: "The new picture of an App: the same folders as on the disk, opened where a request passes (the way in, the code that answers, the data, the pages, the files for the browser), short words on the lines, the list Parts as the complete tree with a reason for each folder with no box, the card of the routes, the settings, and what a change of one file means for the pages."
tags: [ikarita, spec, page, layout, tree]
status: stable
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-24T17:52:43+09:00" }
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

| App | The way in | The answer | The data | The page | The browser files |
| --- | --- | --- | --- | --- | --- |
| CakePHP | `config/routes.php` | `src/Controller/` | `src/Model/` | `templates/` | `webroot/` |
| Laravel | `routes/` | `app/Http/Controllers/` | `app/Models/` | `resources/views/` | `public/` |
| Symfony | `config/routes.yaml`, or the controllers with route attributes | `src/Controller/` | `src/Entity/`, `src/Repository/` | `templates/` | `public/` |
| Rails | `config/routes.rb` | `app/controllers/` | `app/models/` | `app/views/` | `public/` |
| Django | each `urls.py` | `views.py` or `views/` | `models.py` or `models/` | `templates/` | `static/` |
| FastAPI, Flask | the files with routes | the same files | the files with database models | `templates/` | the static folder |
| Next.js, Astro, SvelteKit, Nuxt | the folder of the pages (`app/`, `pages/`, `src/pages/`, `src/routes/`) | the same folder | the files that a page or a route imports and that use a database | the same folder | `public/`, `static/` |
| Go, Rust | the files with routes | the files of the handlers | the parts that use the database | the templates that the reader knows | the static folder (28a) |

- **One part can be two stations.** In Next.js the folder `app/` is the
  way in, the answer and the page. It is one box, with one line `request`.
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
| row | a file or a folder that needs no box of its own: a file of the settings, a folder of templates |

- **The names end with `/` for a folder**, with the folder icon of the tree.
- **The fact line of a station says numbers that help:** `153 URLs, 118 of
  them under /admins`, `25 files for /admins, 16 files for /`, `27 tables,
  26 entities`. Each number comes from the map data.
- **At most 12 items in one frame**, the stations first. The last row is
  then `+N more`, and a click opens the folder.

## The order

- The way in is at the left, then the answer, then the pages at the right.
  The data is below the answer, the browser files below the pages, and the
  stores below the frame of the App.
- Inside a frame the station is first; the other items have the order of
  the tree. The list at the left always has the order of the tree.
- No line passes behind a box or through a word.

## The head of the frame

`CakePHP app shop · 4 of 9 folders drawn`, and at the right one quiet line:
`not drawn: bin, plugins, resources, tests, vendor, and the files at the
top`. So a person knows at once that a folder is not forgotten.

## The words on the lines

A line between two stations has the word of the table above. Another line
of the first picture has a word when the fact of its relation gives one:
`sends e-mails`, `loads`, ``reads `content` ``. A line with no known word has
none. The word is never a guess.

**The lines to the settings are hidden** until the person selects the
folder of the settings or one of its files. Almost each file uses a
constant or a setting, so these lines would hide the path of the request.

# The routes

The way in is a part with a card. The card has all routes in one list:

- grouped by the code that answers, each with its path at the left and the
  page that it shows at the right; `—` means no page;
- a field `Paste or type a URL`: it takes a complete address, a path or a
  part of one, and shows the routes that match;
- a click on a route selects the file of the code that answers it.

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
- The card of a file with constants says how many files use them.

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
- **A folder with no box is in the list, in grey, with its reason:**
  `tests/ · test code`, `vendor/ · third-party code`, `plugins/ · empty`,
  `resources/ · translations`, `bin/ · command line`. The reasons are the
  ones of `leftOut` (D232). A click on such a row opens it in the list and
  does not change the picture.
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
- **Pages to check:** each route that shows the file, with its address: from
  the file to the templates that include it, to the code that shows them,
  to the routes. At most 16 routes in the small card, then `+N more`.

The boxes say the numbers: `16 of 153 routes`, `11 controllers`. The path is
approximate when one of its lines is (dashed), and the card says it.

# One level deeper

The picture of an open folder keeps the two rules. The parts outside it
show their complete path (`templates/Admins/`), and the lines have their
words. The size of the picture does not change when a card opens (D331).

# What the map did not look for

A reader with no station for an App says it: `the way in of this app: no
pattern of ikarita knows its routes`. The entries of today stay.

# Related

- [33b: the work](/spec/33b-request-map-work.md)
- [The folder map](/spec/20a-folder-map.md)
- [The tree and the path](/spec/12d-page-tree-path.md)
- [Content folders and static folders](/spec/28a-content-and-static-folders.md)
- [The routes and the views of PHP](/spec/31e-php-routes-views.md)
