---
type: Spec
title: "ikarita spec 33b — the map follows the folder tree and the path of a request: the work"
description: "What the map data, the core, the readers, the page, the committed map and a share need for the picture of 33a, the layout of frames in the core, the size of the page, the releases, the test that a person finds the parts, the decisions that change and the answers of the owner."
tags: [ikarita, spec, page, layout, tree, work]
status: stable
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-24T21:12:24+09:00" }
verified: { by: "human:adusingi", at: "2026-12-24T17:16:40+09:00" }
---

This file is the second of two files. [33a](/spec/33a-request-map.md) says
what the reader sees.

# The map data

| # | Need |
| --- | --- |
| 1 | Three shared kinds with the role `inside`: `route-file` (the way in), `template-folder` and `config-folder`. Their stable names have the path from the root: `route-file:config/routes.php`, `template-folder:templates/Orders`, `config-folder:config`. |
| 2 | A field `stations` of a part: a list of `way-in`, `answer`, `data`, `page` and `browser`, not there when empty (D770). The reader gives it from a fact, never from a name only. |
| 3 | New facts of a relation: `runs-route` (from the way in to the code that answers), `shows-page` (from the code to the folder of the template), `includes-template`, `loads-script`, `uses-setting`, `sends-mail`. Each has its place in the code. |
| 4 | `tree`: the folders and files of the list, with the reason of each folder with no box. |
| 5 | These parts need no description: a route file, a template folder, a settings folder and their files. They have facts (the rule of 28b, need 2). |

The map data gets a new format and the snapshot a new version. A share of
an older version opens with the view of its version (D84). The numbers are
format 9 and snapshot 12 (D770).

# The core

The core calculates each place, as today (D91, D92): the same map gives the
same picture, and the page only draws it. The prototype placed the boxes by
hand. **The automatic places of the frames are the hardest part of this
work**, so they come with their own tests before a reader uses them.

1. **The columns.** Way in, answer, pages. A frame that holds two stations
   is in the column of the first one.
2. **The rows of a column.** The answer above the data; the pages above the
   browser files.
3. **Inside a frame.** The large boxes take the width of the frame. The
   small boxes are between them, in rows of two to four. The rows of a
   frame are one list.
4. **The width.** The picture fits a stage of 3 to 2 (D265). When it does
   not fit at 80 % in 1440 × 900, the frames show fewer small items (then
   `+N more`), never smaller text.
5. **The lines** leave a box at the side of their target and get a free lane
   between the frames. The word of a line has a place of its own; the core
   gives this place.
6. **An App with no station** keeps the places of 08a.
7. **The quiet boxes** of the other top folders (33a, D759) come from the
   rows of the list, so a page that leaves the computer names no folder that
   its list does not name. They are one block with one size: 42 points high,
   at the right of the frame of the App in one or more columns, or below the
   first or the last column (D777). The core gives `path`, `x`, `y`, and the
   words when the row has no reason. The page takes the name and the reason
   from the row.
8. **Below the App** the stores are first, then the boxes with a line, then
   the others. With more than two rows, the others start beside the stores.

The walk from a changed file to its routes is in the core too. It follows
`includes-template`, `shows-page` and `runs-route` backwards, visits each
file one time, and gives the complete list; the page cuts it.

# The readers

| Reader | It has today | It needs |
| --- | --- | --- |
| PHP | the routes, the views of each controller, the services | the parts of need 1; which template includes which (`element`, `extend`, `@include`, `@extends`); the constants of the settings |
| Ruby | the routes and views of Rails | the same; `render` and layouts |
| Python | the routes and templates | the same; `{% include %}`, `{% extends %}` |
| JavaScript | the pages, the routes, the calls | the station of the pages; the scripts of a static folder with no `package.json` |
| Go, Rust | routes, handlers, static folders | the stations |

# The page

- The page draws frames in frames, the three sizes, the words of the lines
  and the list as a tree. It calculates no place.
- **The size.** The style and the script are 177 764 of 180 000 bytes (D336).
  The patch of the prototype has about 14 000 bytes with its places by
  hand, which the core will do. The estimate for the page alone is 8 000 to
  10 000 bytes. It does not fit in 180 000, so the limit is 192 000 bytes
  (D748).
- **The list of all files** makes the data larger. `example-fleet` has
  283 421 of 285 000 bytes (D338). The tree is written with each folder one
  time. A repository with more than 5 000 files with no part has only the
  number of files of its deepest folders (D752). Measured: the tree of
  `example-fleet` is 3 516 bytes, and the page has 281 851 bytes, because a
  part whose row is its file has its path one time (D751).
- The first picture still shows in less than 300 ms (D339, D712).

# The committed map and a share

- The committed map gets a page for each new part, and its first page names
  the way in, the answer, the data and the pages.
- **A share holds the names of all files of the list**, also of the files
  that the map did not name before (tests, documents). The snapshot is
  locked in the browser before it leaves the computer (14d), and the
  message of `share` must say that the names are in it.

# The releases

The owner prefers small releases (D213). Each one helps a person alone.

| Release | Content | What a person can do then |
| --- | --- | --- |
| A | The list "Parts" is the complete tree, with the reason of each folder with no box. Each language. | Find each folder, and see why it has no box |
| B | The frames, the stations, the words, the card of the routes: **CakePHP and Laravel** | See the path of a request in the first picture |
| C | The pages to check after a change, for CakePHP and Laravel | Know which addresses to test |
| D | Rails, Django, Symfony, FastAPI and Flask | The same for these apps |
| E | Next.js, Astro, SvelteKit, Nuxt, Go and Rust | The same for these apps |

Each release has a picture of a real app, in ink only, that the owner
judges before the publication.

# The tests

- **The test that a person finds the parts.** For each framework an example
  repository and a list of questions with one right answer: "Where does a
  request come in?", "Where is the page of this address?", "Which database,
  and which file chooses it?", "Where is `config`?", "Which addresses must I
  check after a change of this template?" (release C), and for the other top
  folders "Where is `bin`?" and "Where is `resources`?" (D759). The test finds each answer in
  the first picture, or in the card after one click. A fact that needs more
  clicks fails.
- **The tree test:** the list has exactly the folders and files that git
  gives, also the hidden ones, in the order of the page of GitHub (D750). A
  test compares them for each example.
- **The rule of the folders:** each box that has a code path is in the frame
  of its folder. A test fails when a part is outside its folder.
- **The places:** no line crosses a box or runs on the border of a frame, no
  word is on a line, and the same map gives the same picture, for 1, 12 and
  200 items in a folder, and for 3, 12 and 40 other top folders (D759).
- **Real apps:** for each framework two public apps, read only. The worker
  compares the routes, the pages and the settings with the code by hand.
- The browser tests in the three engines, and the pictures at 1440 × 900
  and 1024 × 768.

# The decisions that change

| Decision | It said | Now |
| --- | --- | --- |
| D167 | The tree shows the parts, in their folders | The tree shows the folders and files, with their parts |
| D203, 31b | Settings are left out; one quiet line counts them | The folder of the settings is on the map. Tests, scripts and third-party code still have no box, and the list names them |
| D210 | The first picture shows closed folders | The folders of the path of a request are open |
| D578 | A view is an item on a card, with no box and no line | The folders of the templates are parts with lines; a view is still no box on the first picture |
| D92, 08a | A part is above the parts that it uses | In an App with stations, the path goes from left to right |

The new rows are D740 to D749, D759 and D770 to D784 in
[decisions](/decisions.md).

# What release B leaves for later

- The scripts of a static folder with no `package.json` (issue #11).
- A Laravel app with its models directly in `app/` has no station `data`.
- The layout that CakePHP uses with no name in the code has no line
  (release C).
- A plugin with its own routes is a quiet box. The way in counts the URLs of
  the whole App, and the box of the controllers only its own.

# Out of scope

- A search in the list (the field of the routes is the only new search).
- The order in which the code runs inside one function.
- The content of a template, except the names of the templates that it
  includes.
- The messages and the dates of the commits in the list.

# The answers of the owner

The owner answered the two open questions on 2026-12-24:

1. **The size of the page:** the style and the script have at most 192 000
   bytes (D748). The first picture still shows in less than 300 ms.
2. **Release A is first:** the complete tree (D749).

There is no open question.

# Related

- [33a: what the reader sees](/spec/33a-request-map.md)
- [The places: rows](/spec/08a-places-rows.md)
- [Decisions](/decisions.md)
