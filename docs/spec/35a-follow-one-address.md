---
type: Spec
title: "ikarita v0 spec — follow one address"
description: "How a person follows one address of an app: how to choose it, the first picture with only its way, the card in words, the facts and the data behind it, its limits, and the work."
tags: [ikarita, spec, page, request, php]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-30T16:43:53+09:00" }
---

The first picture shows how all requests move ([33a](/spec/33a-request-map.md)).
This one shows **one** request: which code answers it, which tables it can
read and write, which page comes back, and what goes out to a service. It is
initiative I4 of the [initiatives](/initiatives.md). It answers questions 2
and 4 of the brief for one address.

It works for CakePHP and Laravel, and for Rust with Axum
([35b](/spec/35b-follow-one-address-rust.md)), and for Next.js
([35c](/spec/35c-follow-one-address-nextjs.md)). Go comes next.
For each other framework an address stays as it was: a row selects the file of
its code.

# How a person chooses an address

There is no new screen and no question (D851).

| Where | What a person does |
| --- | --- |
| a row in the card of the routes | a click follows the address |
| a row in `Addresses to check` | the same |
| a row in `Entry points and pages`: the card of the App, of a controller, of a folder | a click on the address follows it (D890, D1171) |
| the field `Paste or type a URL`, on the card of the routes and of the App (D891) | Enter follows the address when one row is left |
| a link | names an address ([12f](/spec/12f-page-position-keys.md)) |

- The name of the file above the rows still selects the file. Step 2 of the
  card has it too, so no way to the file is lost. The URL of a row that the map
  can follow has the look of a link, and the name of the file is quiet and
  smaller (11 px), with a line under it only under the pointer or with the
  focus: the URL looks like the thing to click (D1077, D1171). When the map can
  follow no address below the name of a file, the name has the look of a link.
- A row joins the HTTP methods of an address that run the same code
  (`PUT PATCH`). Methods that run different code have their own rows.
- The text of the position has the key `follow` with the label of the address
  (D852): `#follow=GET%20/books/%7Bid%7D/lend`. `follow` stands never with
  `sel` or `view`; `open` names the App when it is not the one of home. When
  the map cannot follow the address, the page says so in the note and shows
  home. `ikarita open` and `ikarita share` accept the key and check it
  ([10a](/spec/10a-commands.md)).
- `Close`, Escape and each other change of the position leave the address.
  Back returns to it.

# The picture

The same first picture, with each box in the same place (D853). `Follow` in the
card of a part of an open folder stays on that folder when its picture has each
step (33i, D1088).

- **The way is strong:** the routes, the box of the code that answers, each
  box whose code uses a table, the box where the line to the store starts, the
  page, the store and the services. The other boxes are quiet.
- **Only the lines of the first picture show**, and only between two boxes of
  the way. The routes have only the line to the code that answers; with no
  code, the line to the page. A line that the first picture hides stays
  hidden: a small box on the way has its number and no line.
- **A line is dashed when each step that uses it says `Perhaps`**, and solid when
  one step is sure (D999). For a line to a store or a service, the steps are the
  ones whose code is in the box where the line starts, else each step that names
  it. The normal picture does not change, and the legend has the words of the
  picture that shows.
- **The word of a line to a store is true for this address:** `reads`,
  `writes`, or `reads and writes`.
- **The boxes say the real names:** the address, `BooksController::lend`,
  `reads books`, `view.php`. With more than 3 tables, or with no room for the
  names, a box says `reads 5 tables`.
- **The number on a box is the number of its step in the card.**
- **A box of code that the address passes with no step** has its normal light, and no number and no line (D1146). A
  folder of static files stays pale. The card has the files under `Other files that it passes`.
- **A file whose folder has no box** is in the row of the file, or in the row
  `+n more` of the nearest frame: `books/show.blade.php`, or its last name
  when there is no room.

An open folder has its line to the database only when one of its own files asks the database on
this way. A folder that is on the way because it calls a service has no such line. When no
other box of the way has a line to this database in the picture, the line stays, so that the
way is connected.

# The size

The card is 380 px wide, and it must hide no part of the way (D854):

1. The list "Parts" closes. The button `Parts` opens it again.
2. Each lit part shows beside the card: the boxes, the lines and their words
   (D1000). The picture has the scale of the complete picture, or 75 % when
   that is more. What is not on the way can leave the window.
3. When the lit parts do not fit at that scale, the picture gets smaller,
   until they fit, but never below 50 % (D905). So a wide way can have less
   than 75 %: no part under the card is more important than the size.
4. When the way does not fit at 50 %, the picture moves, so that the most
   boxes of the way show.

The line of the request is on the way only when it goes to a box of the way. In
a Next.js app it can go to the proxy, which no step names: then it does not
show, and it does not make the way wider.

Leaving the address brings the list and the scale back. **This is an
exception to D331**, which never changes the scale for the card, because the
text became too small to read. The owner confirmed the exception on
2026-12-25.

In a window narrower than 760 px the card is under the picture.

The card folds to one line ([12e](/spec/12e-page-card.md), D1076). The lights and
the numbers of the way stay, and the picture does not move. `Fit`, or the next
address, then uses the full width of the stage. In a window narrower than 760 px
the line is at the bottom, not in the middle of the picture.

# The card

```text
GET /books/{slug}
1  web.php sends it to the code.                   routes/web.php:73
2  BookController::show answers it.                BookController.php:120
3  It can read entities, roles and slug_history.   BookQueries.php:29 entities ...
4  The map cannot name the table of 2 queries. Perhaps it uses more tables.
5  It can show the page books/show.blade.php.
Other files that it passes 77
What the map does not follow
```

- An address with `…` has one sentence below its title: `The map does not know the part of this
  address that it shows as “…”.` It is the same for each language (D1019).
- The card names the code without the method: `FeedingDelete answers it.` The address above has the method.
- The order is fixed: the routes, the code, reads, writes, queries with no
  known table, services, the page. It is the order of the kinds, not a promise
  about each line of code.
- More than 6 tables stand in a list by folder (D902, 35b). It is the folder that makes the tables when their names start with it, as in
  Django (D1164): `people/: people_badge`. The tables that no such folder makes are below `other tables`.
- A file that only joins the routes of the address is in step 1 too (D901).
- The tables of the function that answers are first, then the ones that the
  address names, then the most used.
- Each place opens the file at its line in the page of the local server
  ([34a](/spec/34a-read-files.md)), as each other place of a card (D1111). In a
  file or a shared map it is a link to the commit, when there is one.
- In `Other files that it passes` a folder opens to its files, each one a link
  in the same way. These places have no line.
- `can` means: the code of this address can reach it. A request does not
  always do it (D835, D855). `Perhaps` marks what the code does not say for
  sure.
- With no page the card says `The map finds no page. It can answer with data,
  or go to another address.`

## What the map does not follow

The card always has this list, also when the map found no gap: a table can be
missing with no sign. The words come from the reader (D900). For PHP:

- the code before each address: sign-in, permissions, middleware
- events and jobs that this code starts
- code that the app chooses only when it runs (a facade, an interface that a
  service container fills)
- queries that the page itself starts
- rows that the database or an association deletes with others
- tables that only the text of an SQL query names, or a rule for each query of a
  model (a global scope of Laravel)
- relations of an object when the code does not say its type
- a service that a package calls: the reader knows the file, not the method

# The facts of the PHP reader

The form is the one of [33d](/spec/33d-request-map-rust-work.md): stop, table,
read or write, sure, place (D856). Two facts are new: the queries whose table
the code does not name, and the lines of each function.

| | Read | Write |
| --- | --- | --- |
| CakePHP | `find`, `get`, `findBy...`, `exists`, `paginate`, `contain` | `save`, `saveMany`, `delete`, `updateAll`, `deleteAll`, `associated` |
| Laravel | `get`, `first`, `find`, `count`, `paginate`, `with`, `load`, a relation, a model in the parameters of the method | `create`, `save`, `update`, `delete`, `attach`, `sync`, `increment` |

- **The table of CakePHP:** `setTable` in `initialize`, else the name of the
  table class. `fetchTable('X')`, the property of a controller and the
  associations give the class.
- **The table of Laravel:** `$table`, else the plural name of the model;
  `DB::table('x')` gives it directly.
- Also followed: the callbacks of a table (`beforeSave`, `afterSave`), the
  scopes and the finders, the type that a method returns, and the traits and
  the base classes, each in the class that uses them. A union type counts as
  its first class.
- **A joined table is read too.** The reader takes the fixed text of `join`,
  `leftJoin`, `innerJoin`, `rightJoin`, `crossJoin`, `from` and `find` with the
  option `join`: `'users as u'` is `users`. The list of CakePHP
  (`['Lessons' => ['table' => 'lessons']]`, `['Lessons' => 'lessons']`) can stand
  in the call or in a variable of the same function, also when the function
  builds it in steps.
- **An association or a relation gives its table** when a table class or a model
  declares it: `contain`, `matching`, `innerJoinWith`, `leftJoinWith`; `with`,
  `load`, `whereHas`, `withCount`. When there is a table between the two
  (`belongsToMany`, `through`, `morphToMany`), it is read too.
- **A joined query** (`'table' => $sub`, `joinSub`) is no gap: its own table
  counts.
- **When the code makes the name at run time**, or no class declares the
  association, the query counts as one whose table the map cannot name. It is the
  same for `DB::select` and `DB::statement`.
- **The secret rule:** the names of tables and functions are in the data, and
  no value of a query.

# The data

The snapshot is version 17 (D850, D900). Its key `ways` has one row for each file:

```text
[path, [[line, routes]], [[name, line, routes, uses]], [first, joined]]
uses = [[line, kind, name, exact routes, approximate routes]]
```

- `routes` of a line: the ones that this line sends to the code. `routes` of a
  function: the ones that it answers. Each list has the runs of the key
  `reach` ([14a](/spec/14a-sharing.md)).
- `first` and `joined`: the routes that come in at this file, and the ones
  whose routers it joins on the way, when the route is in another file (D901).
- `kind` is `reads`, `writes`, `open` (no known table, the name is empty),
  `calls` (the stable name of a service) or `shows` (the path of a template).
- It is a list, so a shared map can lose a row and name no file that is in no
  commit (D757, D780).

**The way is narrower than the addresses to check.** A step from the body of a
class to one of its functions does not count for the way: the class around a
function does not run the others. So `beforeFilter` and a constructor are "the
code before each address". `Other files that it passes` counts the files of
the key `reach`, thus the two lists agree.

The key `wayLimits` has a row for each App: its name, the list "What the map
does not follow", and its libraries that write queries with no text of SQL.
When a reader gives no limits, the App has no way of an address.

An app with no address gets no byte.

# How sure it is

Each expected fact of the two examples (`php-cakephp-workshop`,
`php-laravel-theatre`, 13 and 12 addresses) was written by hand before the
reader ran. In four public apps 20 more addresses were compared by hand. For
uses that are many steps away, only the line of the use was read.

| Public app | Addresses | With a table | Read / write | Tables, most |
| --- | --- | --- | --- | --- |
| tatoeba2 | 400 | 296 | 286 / 154 | 10 |
| passbolt_api | 345 | 287 | 276 / 195 | 19 |
| BookStack | 350 | 294 | 289 / 128 | 24 |
| monica | 1 181 | 1 047 | 1 040 / 549 | 28 |

An independent script compared the joined tables of the 2 247 addresses that it
could follow in these apps. It reads the text of each method on the way, with no
part of ikarita:

| Joined tables | In the code | Missing before | Missing now |
| --- | --- | --- | --- |
| named by a text | 627 | 79 | 0 |
| named by an association or a relation | 1 199 | 14 | 6 |

The 6 are in 3 addresses of monica: a model of a package, and relations of an
object with no type in the code. The card now says for 435 addresses that the map
cannot name the table of a query; before, it said it for 221.

**A table that the card names is almost always right. The list is not
complete.** The known gaps are in "What the map does not follow". A package of
CakePHP plugins with no app (croogo) has no steps, so its addresses select
their file.

# The work

| Step | What | State |
| --- | --- | --- |
| A | the facts of the PHP reader | built |
| B | the data, the picture, the card, the position | built |
| C | the same for Rust ([35b](/spec/35b-follow-one-address-rust.md)) | built |
| D | the same for Next.js ([35c](/spec/35c-follow-one-address-nextjs.md)) | built |
| E | the same for Go | next |
| later | the view Change with an address: which files of the way changed | its own release |

# The tests

- The facts of the two examples, by hand (`expected/request.txt`), and the
  same tables in the card of the page.
- Each form of a join, in the call and in a variable; a query as a table; a name
  that the code makes at run time; a closure has its own variables.
- A class does not run its other functions; a use in a base class has the
  place of the base class.
- No box moves; only lines of the first picture; no cut text in a box; the
  each lit part of the way at the left of the card, at 1440 × 900 and in the size of
  the map of the home page; at 75 % or more when the way has the room.
- Hostile addresses in the link are only text; an unknown one says so.
- The keyboard, the names for a screen reader, 1024 px and 390 px, in the
  three engines.
- A shared map names no file that is in no commit.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D850 | The data |
| D851 | How a person chooses an address |
| D852 | How a person chooses an address (the link) |
| D853 | The picture |
| D854 | The size |
| D855 | The card |
| D856 | The facts of the PHP reader |
| D890, D891, D1077, D1171 | How a person chooses an address |
| D1076 | The size |

# Related

- [33a: what the reader sees](/spec/33a-request-map.md) and
  [33b: the work](/spec/33b-request-map-work.md)
- [33c](/spec/33c-request-map-rust.md) and
  [33d](/spec/33d-request-map-rust-work.md): the Rust form and its facts
- [The picture](/spec/12b-page-map.md) and
  [the position](/spec/12f-page-position-keys.md)
- [Sharing: the snapshot](/spec/14a-sharing.md)
