---
type: Spec
title: "ikarita spec 33b — the map follows the folder tree and the path of a request: the work"
description: "What the map data, the core, the readers, the page, the committed map and a share need for the picture of 33a, the layout of frames in the core, the size of the page, the releases, the test that a person finds the parts, the decisions that change and the answers of the owner."
tags: [ikarita, spec, page, layout, tree, work]
status: stable
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-31T21:25:43+09:00" }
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

The walk from each route to its files is in the core too: see "Release C"
below. It gives the complete list; the page cuts it.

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
  (D748). It is 224 000 bytes today (D997).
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
| C | The addresses to check after a change, for CakePHP and Laravel | Know which addresses to test |
| D | Rails ([33f](/spec/33f-request-map-rails.md), [33h](/spec/33h-request-map-rails-addresses.md)), Django, Symfony, FastAPI and Flask | The same for these apps |
| E | Next.js ([33g](/spec/33g-request-map-nextjs.md)), Astro, SvelteKit, Nuxt, Go and Rust | The same for these apps |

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

The new rows are D740 to D749, D759 and D770 to D784, and D786 to D794 for release C, in
[decisions](/decisions.md).

# What release B leaves for later

- The scripts of a static folder with no `package.json` (issue #11).
- A Laravel app with its models directly in `app/` has no station `data`.
- A plugin with its own routes is a closed box, with the number of its URLs.

# Routes in several places

An App can declare its routes in several places: the main file, a plugin, a
package, an engine, or the settings of the framework.

- **A request starts at the main file** (D1070): `config/routes.php`, `routes/`
  or `config/routes.rb`. It is the way in when at least one of its routes has a
  known class, also when a plugin has more routes. Before, the place with the
  most routes was the way in. In the public app cakephp-sandbox this was the
  class of a plugin.
- **Each place has its own number** (D1071). The way in counts only the URLs
  that its own files declare. A closed box of a folder with other route files
  says their number: `plugins/`, `344 URLs`. A URL that two places declare
  counts at both. A URL with no known file counts at the way in.
- **Each large place has its line `request`** (D1074). The App loads a
  plugin, and the plugin adds its own routes: such a request does not pass
  the file of the main routes. The line needs only a fact that the map has,
  the files that declare the URLs. The map has no line from `routes.php` to
  `plugins/`, because no reader reads where the App loads a plugin. The line
  goes to the outermost large box or open folder that holds neither the way
  in nor the code that answers. When a person follows one address, or selects
  one commit, only the line to its place is bright.
- **A quiet box has no line.** It says the number beside its reason: `part of
  the Laravel app · 1 URL`. The number replaces another number, such as `214
  parts inside`.
- **A page of a JavaScript library is no URL of the App.** Before D1071,
  cakephp-sandbox had 377 URLs: the file `jquery.maxlength/index.html` in
  the static folder of a plugin counted too. Now 32 and 344 are the 376 URLs
  of the card.
- The card of the way in still lists all routes of the App. When some are in
  other files, it says so: `routes.php has 32 of them. 344 are in other files.`

In Go and Rust, the box of the routes counts the URLs that it joins, and the
line at the bottom counts all ([33c](/spec/33c-request-map-rust.md)). A Python
app has no picture of a request, so no box has such a number.

# Release C: how the map finds the addresses

**The data of the reader.** The PHP reader gives a graph. A *stop* is a file,
or one method of a file; a *step* goes from a stop to the next one and is
exact or approximate; a *start* is a route with the method that answers it.

- A method goes to the methods of its class that it calls, to the class
  around it, to its traits and its base classes, and to the methods that the
  framework runs by itself (`initialize`, `beforeFilter`, a constructor,
  `rules`).
- A call goes to one method of the next class when the code says the class of
  the object: the type of a parameter or of a property, `new`, a static call,
  the type of a result, `app(X::class)`, or a table or a component of CakePHP
  by its name. `find('open')` of CakePHP runs `findOpen`. Else each method of
  the class can run, and the step is approximate.
- A method goes to the settings that it reads, to the page that it shows and
  to the layout around it (D787). A template goes to the templates, the
  scripts and the styles that it names.
- A call of an interface goes to the class that has it. With more than one
  such class the step is approximate.
- A model does not go to another model (D788).

**The core** walks from each route, first only the exact steps, then all. It
gives for each file the exact routes and the approximate ones. The result is
in the snapshot (D786) and in the pages of the committed map (D791), not in
the map data.

**What the reader does not follow** (D793) is one sentence for each App, with
the end of the paths of its code. The page shows it on the card and the
committed map in its README.

**The view Change of a full frame** (D794): the level has a second picture
only when the first one hides something that changed. It keeps the number of
the items of the first one.

**For the next step** (follow one address) the same graph says which method
uses which file of a table. If it reads or writes, and the name of the table
in the database, come from [35a](/spec/35a-follow-one-address.md).

**Compared by hand** on 2026-12-25 with four public apps: tatoeba2 and
passbolt_api (CakePHP), BookStack and monica (Laravel). It is a sample: two
to four tables, models, elements or templates of each app, compared with a
search in the code. The exact addresses of the sample were in the code. The
addresses that the list did not have come from the ways of "What the map does
not follow" (33a). In passbolt_api and monica many files have also
approximate addresses, and some of these are false. A repository of plugins of
CakePHP with no app (croogo) has no path of a request and no list.

# The components of Livewire

A page of a Laravel app can hold a component of Livewire. Before, the reader did not know
the tag, so a changed component gave no address, and the card said that the map found no
route (D1060 to D1063). The reader follows a component only in an app that names
`livewire/livewire`, `livewire/volt` or `livewire/flux` in its `composer.json`.

| The code | What it gives |
| --- | --- |
| `<livewire:orders.table-row />`, `@livewire('orders.table-row')` | the component of the name |
| `@livewire(\App\Livewire\Row::class)` | the class; a short name with no `\` gives nothing |
| `Route::livewire`, `Volt::route`, `Route::get('/x', Row::class)` | the component answers the route |

A name is, in this order:

1. the class that a provider registers with `Livewire::component('name', X::class)`;
2. the class `Orders\TableRow`, `Orders\TableRow\Index` or `Orders\TableRow\TableRow` in
   `App\Livewire` (3 and 4) or `App\Http\Livewire` (2);
3. the Blade file with the code of the component, in `components`, `livewire` or `pages`
   of `resources/views`, also with the sign `⚡` of Livewire 4. It starts with `<?php`, or
   it has its code in a file beside it. `pages::x` and `layouts::x` are in these folders.

When 2 and 3 both exist, the code does not say which one runs: the two are `approximate`
in a page, and a route gets none of them.

**The view** of a class is the one that `render` names. With no `render`, it is the usual
one: `LikeArticle` has `livewire/like-article`.

**What runs:** `render`, `mount`, `boot`, `booted`, `rendering`, `rendered` and `dehydrate`
run when the page shows, so their data is on the way of the address. Another method runs
when a person uses the page: its files are `approximate`, and it is not on the way.

**Not followed:** the PHP code in a Blade file, a name that the code makes, the layout of a
component, and other folders in `config/livewire.php`. One sentence at the end of
`Addresses to check` says it, only in an app with Livewire.

**The folder of the components is a station** (D1189): it answers a request, as the
controllers do, when a route runs a component or a page shows one. It is
`app/Livewire` or `app/Http/Livewire`. When the routes run only components, this
folder is the only code that answers, and not the folder in it with the most of
them. With no route and no page that names one, it has no station: the map does not
guess.

# Out of scope

- A search in the list (the field of the routes is the only new search).
- The order in which the code runs inside one function.
- The content of a template, except the names of the templates that it
  includes.
- The messages and the dates of the commits in the list.

# The answers of the owner

The owner answered the two open questions on 2026-12-24:

1. **The size of the page:** the style and the script have at most 192 000
   bytes (D748; 224 000 today, D997). The first picture still shows in less than 300 ms.
2. **Release A is first:** the complete tree (D749).

There is no open question.

# Related

- [33a: what the reader sees](/spec/33a-request-map.md)
- [The places: rows](/spec/08a-places-rows.md)
- [Decisions](/decisions.md)
