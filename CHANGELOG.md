---
type: Changelog
title: ikarita changelog
description: "What each version of ikarita changed for its user, the newest first, with what an update changes in your repository."
tags: [ikarita, changelog]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-31T23:03:20+09:00" }
---

# Changelog

What each version changed, the newest first. Each text is the text of its release: a limit
that it names can be gone since then. The limits of today are in the
[docs](https://ikarita.dev/docs/limits). How to update is in
[Update and remove](https://ikarita.dev/docs/update-and-remove#update).

## `0.1.0-alpha.67`

New since `0.1.0-alpha.66`: **in a FastAPI or a Django app, an open folder tells its part of the way.** Before, it was a list of files
and lines with no order. Next.js, Rails, CakePHP, Laravel, Rust and Go had this picture already.

- **At the left is who asks the folder.** The arrow `request` goes to the file where the first picture says it: `urls.py` of the project,
  for example `145 URLs in 7 files`, or the file of the FastAPI app.
- **In the middle, each file says what it does,** for example `/bills/all/ +2 · reads and writes 2 tables` or `table bills_bill`. Click
  `+23 more` to see the other files.
- **At the right are only the files that the folder uses,** and below or beside them the tables and the services.
- **A file that only names a model asks nothing,** for example a serializer, a form or a type of the database.

**A schedule stands at the left of an open folder,** below the request: it starts work there. More than three of one kind are one frame,
for example `Celery schedules · 11 start work here`. Before, each one was a box below the folder, and in a large app the picture was too
small to read. This is also for the schedules of Laravel, and for cron jobs and queue consumers.

**Repaired:** in an app with two FastAPI programs, the way of an address could go through the file of the other program. We saw it in one
public app: one file had addresses to check that never use it. A long name beside the word `outside` now stays in its box.

**What it does not have yet:**

- Django includes a list of routes by its name in a text, so this line `runs` is dashed.
- In a full folder, no line shows between the rows. The card of a file has each of them. It is the same for each language.
- When the settings do not say which database it is, the tables have no box: the head of the folder has their number.
- The code behind GraphQL is not followed. A folder with such code shows only which files use which.
- A folder that uses very many others has a long column at the right, and its picture is small.
- The tables that only the middleware, a template or a package of Django uses are not in the picture. The card of an address says it.
- The words `read` and `written` come from the code that a request reaches. A write that only another command does, for example a
  program that fills the database or a task of Celery, does not show there.

Flask, Symfony and plain TypeScript keep the picture that they had.

**The page of a Python app is larger,** because each folder has more words and lines: 2 to 19 % in 13 public apps. In million bytes:
fastapi-realworld-example-app 0.33 to 0.37, healthchecks 0.68 to 0.80, NetBox 3.0 to 3.6, and Saleor 5.3 to 5.7. The first picture is
ready in 26 to 72 ms, at most 9 ms later than before.

The commands do not change.

**When you update,** `ikarita check` can fail until you run `ikarita map`, or commit, one time. We compared the pages of the map of 13
public Python apps: one page of one app changes, the one with the false addresses. Commit `docs/ikarita/`, `AGENTS.md` and the CI job
file together. When you use the comment, commit its job file too. Then each person of the team needs `0.1.0-alpha.67`. Your descriptions
stay.

## `0.1.0-alpha.66`

New since `0.1.0-alpha.65`: **in a Laravel app, an open folder tells its part of the way.** Before, it was a list of files and lines with
no order. Next.js, Rails, CakePHP, Rust and Go had this picture already.

- **At the left is who asks the folder.** `routes/` is first, for example `58 URLs`, with the arrow `request`.
- **In the middle, each file says what it does,** for example `/debug +5 · reads and writes 9 tables`, `table articles` or
  `shows likes.blade.php`. Click `+23 more` to see the other files.
- **At the right are only the files that the folder uses,** with the models first, and below them the tables and the services.

**The components of Livewire are on the way of a request.** Their folder was a small box with no arrow, also when these classes read
and write most of the data. When a route runs a component or a page shows one, the folder now stands beside the controllers: the routes
have a line `runs` to it, the pages a line `shows`, and it has a line `asks` to the models. This is for `app/Livewire`, and for
`app/Http/Livewire` of Livewire 2.

**Some words were false, and they are repaired:**

- A Laravel model with `#[Table('…')]` had the name of a table that does not exist.
- A cast, an enum or an interface that only names a model said `asks the database`.
- Two methods of one address in two controllers were two URLs in the folder and one in `routes/`. This was in CakePHP too.

**In CakePHP, Rust and Go, open folders change a little too.** A database with most of its lines from the right stands at the right end
of its row, so that these lines do not pass through the open folder. In CakePHP and Rust, a closed folder says what it has, for example
`has 31 files`, because `31 files` looked like the number that the open folder uses.

**On a phone, an open folder starts at its own files.** Before, the screen showed first who asks the folder, and its files were at the
right end or outside. The arrows that end at the left border say that something is there.

**What it does not have yet.** The words `read` and `written` come from the code that a request reaches. A write that only another
command does, for example a program that fills the database, does not show there. In a Laravel app this is also true for an artisan
command and a job of the queue that no request starts. The map does not read another folder of the components in `config/livewire.php`.
In a folder of a large app that uses 15 or more folders, many lines cross. Symfony, Django, FastAPI and plain TypeScript keep the
picture that they had.

**The page of a Laravel app is larger,** because each folder has more words and lines. We measured five public apps, in million bytes:
Laravel.io 0.74 to 0.87, BookStack 2.6 to 3.0, Pterodactyl Panel 3.4 to 4.1, Firefly III 5.5 to 6.7, and Monica 8.7 to 8.4. The first
picture is ready in 35 to 100 ms, 2 to 14 ms later than before.

The commands do not change.

**When you update,** `ikarita check` can fail until you run `ikarita map`, or commit, one time. In a Laravel app with Livewire, the first
page of the map names the folder of the components as code that answers. We compared eleven public apps: only this line of Laravel.io
changes. Commit `docs/ikarita/`, `AGENTS.md` and the CI job file together. When you use the comment, commit its job file too. Then each
person of the team needs `0.1.0-alpha.66`. Your descriptions stay.

## `0.1.0-alpha.65`

New since `0.1.0-alpha.64`: **in a Go app, an open package shows its files and tells its part of the way.** Before, a click on a package
showed no file, because Go has the package and not the file as its smallest part. Next.js, Rails, CakePHP and Rust had this picture
already.

- **At the left is who asks the package.** The file with the routes is first, for example `12 URLs in 5 files`. A package that many others
  use has one row for each of 15, and one box for the rest: `5 more packages use it`.
- **In the middle, each file says what it does,** for example `answers 2 URLs`, `reads harvests` or `uses 8 files`.
- **At the right are only the packages that this one uses,** in a box for each folder at the top. `83 packages used here` is the number of
  this package, and `has 7 files` is what a closed folder has.
- **The files that ask a database come first,** one for each database, and each database has its box. `package asks SQLite` says that
  another file of the same package has the driver.
- The card of a package names packages. The pages of `ikarita map` have no new part for a file.

**A package that only helps the tests gives no address.** The server of a test showed as a part of the way of the app. So the first
picture of some apps has fewer URLs than before: Gitea had 7 and has 6. In Miniflux, the folder `internal/http/server` had 12 and has 8.

**The map names the Go files whose routes it does not read.** An app can make its own router type around a library, as Gitea does. Its
addresses are still not on the map. Now the picture says `URLs are not read`, and the list of what the map did not look for has these
files.

**The map of some apps never came, and now it does.** `ikarita` worked without an end when many values of an app follow each other in a
circle. In a form of Livewire or in a controller of CakePHP, a property can come from the other properties, and these from the first one.
The reader went on each way between them, and their number doubles with each property. It now reads each one a limited number of times.
Laravel, CakePHP, Rails and FastAPI had this fault, and Symfony had it for route files that load each other. We tested Django, Next.js, Go
and Rust with circles too, and they had none. The maps of the 20 public apps that we compared are the same as before.

**A file no longer loses its part because of another language.** In a repository with two languages, the reader of one language could
leave out a folder that has code of the other one, for example `tests/` with Go packages, or a folder of a CakePHP plugin. These files
were in no part, and a change in them marked nothing. This is repaired for all languages, so other maps than the ones of Go apps change
too.

**What it does not have yet.** The line `request` can go around the rows when the file with the routes is not the first row. In a
package with many files that use each other, some lines cross. The lines to three databases are near each other. A folder that only
holds packages, and a Go module with no route that the map reads, keep the picture that they had. CakePHP and Rust do not have the
words `has 7 files` and `used here` yet. Laravel, Symfony, Django, FastAPI and plain TypeScript keep the picture that they had.

**The page of a Go app is much larger,** because each package now has a picture of its files. Memos: 1.6 to 2.0 million bytes. Miniflux:
0.5 to 1.1. Gitea: 2.2 to 5.3, which is about 630 KB when it is compressed; its first box is ready in 75 ms and not in 48 ms.

The commands do not change.

**When you update,** `ikarita check` fails until you run `ikarita map`, or commit, one time. The pages of some repositories change:
a Go app with a package that only helps the tests loses the addresses of this package, a Go app with its own router type gets the list of
the files that are not read, and a repository with two languages can have more files in a part. We compared seven public apps: the pages
of Miniflux, Gitea and Passbolt change, and the ones of Memos, FoodCoopShop, CakePHP Sandbox and crates.io do not. Commit
`docs/ikarita/`, `AGENTS.md` and the CI job file together. When you use the comment, commit its job file too. Then each person of the team
needs `0.1.0-alpha.65`. Your descriptions stay.

## `0.1.0-alpha.64`

New since `0.1.0-alpha.63`: **in a Rust app, an open folder tells its part of the way.** Before, it was a set of boxes with lines that had no
word. Next.js, Rails and CakePHP had this picture already.

- **At the left is who asks the folder.** The file with the routes is first, for example `lib.rs`, `12 URLs in 11 files`. When the
  folder has its routes in its own files, the arrow `request` goes to them.
- **In the middle, each file says what it does,** for example `/api/user +2 · reads and writes user`. The own file of a folder,
  `mod.rs`, is a row too. Click `+5 more` to see the other files.
- **At the right are only the files and the crates that the folder uses,** and below them the tables and the services.
- **A folder with many others beside it stays large enough to read.** The others become one row each, for example `bikes/`,
  `3 files use it`. The card has each file.
- **An incomplete number says so:** `3 URLs, some can be missing`, in an app with routes that the map does not read.

**A named error asks nothing.** The first picture of a Rust app could say that its folder of errors asks a message broker, because the
code names the error of the library. This was false, and it is gone. A type of a database library that is only named asks nothing too.

**A route has each method one time.** When two branches of the code register one route, its row said `GET GET`.

**What it does not have yet.** A folder that only holds crates, such as `crates/`, keeps the picture that it had, and so does a library
that no request passes. A file with only `use diesel::prelude::*`, in an app with `diesel-async`, does not say that it asks the
database. In a folder with many files that ask each other, some lines still cross. Go, Laravel, Symfony, Django, FastAPI and plain
TypeScript keep the picture that they had.

**The page of a Rust app is larger,** because each open folder now says more: 2 % to 7 % in six public apps.

The commands do not change.

**When you update,** `ikarita check` fails until you run `ikarita map`, or commit, one time. In a Rust app that uses the package
`diesel-async`, the pages now name it, so a file that asks the database only through it has this relation too. The pages of the
other apps that we compared do not change. Commit `docs/ikarita/`, `AGENTS.md` and the CI job file together. When you use the
comment, commit its job file too. Then each person of the team needs `0.1.0-alpha.64`. Your descriptions stay.

## `0.1.0-alpha.63`

New since `0.1.0-alpha.62`: **in a CakePHP app, an open folder tells its part of the way.** Before, it was a set of large boxes, a
database with no tables, and lines with no word. Next.js and Rails had this picture already, and now it has the facts of CakePHP.

- **At the left is who asks the folder.** For the controllers, this is `config/routes.php` with its number of URLs, and the arrow
  `request`. When you open `config/`, the arrow goes to `routes.php`.
- **In the middle, each file says what it does,** for example `/carts/detail/* +24 · reads 4 tables`, or `table carts`. Click
  `+5 more` to see the other files.
- **At the right are only the files that the folder uses,** with the folders of templates that its controllers show, and below them
  the tables and the services.
- **In `Model/`, the tables come first.** `Table/` is open, and `Entity/` is one row with its number of files. An entity does not say
  that it asks the database: only a file whose code opens a table or asks one says it. Its card still has the relation.
- **Each picture of an app has the same number of tables,** or says `22 of 56 tables`. A class such as `BaseTable`, which only other
  table classes extend, is no table. A table of a package that your code asks counts too.
- **Lines that run together are one line with one word.** The card has each relation.

**What it does not have yet.** The route file of a plugin, for example `plugins/Admin/config/routes.php`, has no box of its own: the
arrow goes to the frame of the plugin. A repository that has only plugins keeps the simpler picture. In a folder with many files that
ask each other, some lines still cross. Laravel, Symfony and the other frameworks keep the picture that they had.

**The page of a CakePHP app is larger,** because each open folder now says more: 10 %, 20 % and 37 % in three public apps.

**A chosen box is no longer a little under its card.** This could happen, in each language, when the click gave the note above the
picture a second line.

The commands do not change.

**When you update,** `ikarita check` fails until you run `ikarita map`, or commit, one time. No page of the map changes. Commit
`docs/ikarita/`, `AGENTS.md` and the CI job file together. When you use the comment, commit its job file too. Then each person of the
team needs `0.1.0-alpha.63`. Your descriptions stay.

## `0.1.0-alpha.62`

New since `0.1.0-alpha.61`: **in the view Impact, a click on a box opens its card again.** Since `0.1.0-alpha.30`, a click on many
boxes opened no card in some maps: 34 of the 45 boxes in one public Django app. This was so in maps that show an open folder
with the path of a request. The page showed no reason.

- **Each step of a way is true.** The card says how a change reaches a part, for example `server.py → store.py → db.py`. The open folder
  and its box `other files` were one step before, so a way could stop, or have a step with no name. Now they are two.
- **`other files` has its mark in Impact**, and the note no longer says that nothing uses a database when the folder uses it.

**The helpers stand in two columns** in the first picture of a Rust, a Go or a Python app, when the picture gets at least one tenth
larger. Before, they were one long column with much free width beside it, so each box was small. The most used helper is at the
left, the next one at its right. In four of 20 public apps the picture is larger now, for example 107 % and not 82 %. The others stay as
they are. The picture inside a folder, and the pictures for PHP, Ruby and TypeScript, do not change.

**On a phone**, such a picture starts at the left side of its first box, with its name.

The commands do not change.

**When you update,** `ikarita check` fails until you run `ikarita map`, or commit, one time. No page of the map changes. Commit
`docs/ikarita/`, `AGENTS.md` and the CI job file together. When you use the comment, commit its job file too. Then each person of the
team needs `0.1.0-alpha.62`. Your descriptions stay.

## `0.1.0-alpha.61`

New since `0.1.0-alpha.60`: **click an address in a card to follow it.** Before, a card had a button `Follow <URL>`, and the file below it
looked like the thing to click.

- **The address is the link.** The list `Entry points and pages` shows `DELETE /channels/{id}`, and a click shows its way through the code.
- **The file below it is a quiet link.** It gets a line under the pointer or with the keyboard, and a click opens the code. When the
  map cannot follow an address, the file keeps the clear look of a link.
- **`All routes`, `Addresses to check` and `Different now`** have the same form.
- **On a phone**, the address and its file have a large area each, and the text of a card no longer goes below its two buttons.

The commands do not change.

**When you update,** `ikarita check` fails until you run `ikarita map`, or commit, one time. No page of the map changes. Commit
`docs/ikarita/`, `AGENTS.md` and the CI job file together. When you use the comment, commit its job file too. Then each person of the
team needs `0.1.0-alpha.61`. Your descriptions stay.

## `0.1.0-alpha.60`

New since `0.1.0-alpha.58`: **the map follows a request in a Django app, and it reads the tables of SQLAlchemy and SQLModel in a
FastAPI app.** Before, the map of a Django app had its addresses, its files and its models, but not how a request goes through the
code. The map of a FastAPI app had the way of each request, and said that these tables are not read yet.
`0.1.0-alpha.59` was not published, and all of it is here.

**New for Django:**

- **Follow one address**: each file and each function on the way, the tables that the address can read and write, and the services.
  It works for views that are functions, for the classes of Django, and for Django REST framework.
- **What Django does by itself.** A class such as `CreateView` calls `form_valid`, saves the form and shows a list. The map follows
  these steps for each method, so `GET` and `POST` of one address have their own lines.
- **The rows that no line of the view names**: the rows that go with a delete (`on_delete=CASCADE`), the functions that hear a
  saved row (`post_save`), the table between two models of a `ManyToManyField`, and the tags of `taggit`.
- **The card of a table**: the class that makes it, its columns and its foreign keys. The card of a table between two models says which
  two it joins.
- **The first picture and the "Addresses to check"** have the addresses of a Django app too.

**New for SQLAlchemy and SQLModel, in a FastAPI app:**

- **Follow one address**: the tables that it can read and write, each one with its line. The first picture and the "Addresses to
  check" have them too.
- **A read** is a class or a column in a query, for example `select(User)`, `session.get(User, id)` or `user.items`.
- **A write** is `insert`, `update`, `delete`, `session.add(…)`, and also a new value for a field of a row:
  `user.name = "Ada"`. SQLAlchemy sends that one when the session commits.
- **The tables that no line of the function names.** A `relationship` with `lazy="selectin"` reads a second table by itself, and the
  delete of a row can delete others. The card has the line of the `relationship`, so you see why the table is there.
- **The card of a table**: the class that makes it, its columns, its foreign keys, and the first sentence of the docstring of
  the class.

**What it does not show yet, for Django:**

- **The middleware and the sign-in.** Most requests read the session and the user before your view starts. The card of each address
  says that the map does not look there.
- **The templates.** A template can read more rows, for example `{% for item in order.items.all %}`.
- **The tables that a package uses by itself**, for example the sessions and the permissions of Django, or the ones of `allauth`, and
  the addresses that a package answers. The users of Django are on the map when your own code uses them.
- **The admin.** The map has only one address for it, `ANY /admin/*`, and no way from there.
- **A value that only some callers give**, when the map does not know which. The card says that the map does not follow it.

**What it does not show yet, for SQLAlchemy and SQLModel:**

- **Objects that come through a `Protocol` class.** The code chooses them when it starts. When an app reaches all of its tables
  in this way, the line under the picture says so, for example `the map cannot follow them to the 45 tables`.
- **A table whose name the code makes when it runs**, for example `__tablename__ = snake_case(…)`. "What the map did not look for"
  has the place.
- **A row that is read again after a commit**, only for the answer. The card has the table as a write.

The path of a request in Flask is not on the map yet. [What the map shows for Python](https://ikarita.dev/docs/python).

**We compared the map with the SQL statements of public apps.** A use is one table that one address reads or writes.

- **Django**: three apps (healthchecks, babybuddy and linkding), 570 views, each method for itself, in their own tests. The statements
  showed 3,941 uses, and the map has 2,275 of them. Of the other 1,666, 1,629 are of the first three gaps above, and 37 are in the code
  of the views.
- **SQLAlchemy**: two apps, 79 addresses, asked by their tests or by a script. Of 106 uses, the map has 105. The missing one is a read
  after a commit.

**Clearer, for each framework:**

- When an address uses many tables, its card puts them below the folder that makes them.
- Two files with one name in the way of an address get their folders: `app/main.py and api/main.py join it`. Before, the card said
  `main.py and main.py`.

**Repaired:**

- **A Django app could have far too many addresses.** This happened when `urlpatterns` goes into a new list with the same name, for
  example `urlpatterns = [path("", include((urlpatterns, "shop")))]`. A public app with 71 addresses had 568 on its map.
- A list of routes that the code replaces is no longer on the map, and `urlpatterns += […]` keeps the list that an import gives.
- When a list of routes is too deep for the reader, "What the map did not look for" says so.
- A query on more than one line, with the name of its table in a value, counted two times on the card.
- In "Different now", the full stop after the name of a table could stand alone on the next line.

**The time:** the map of a large Django app, netbox with 1,221 addresses, takes 0.9 seconds. In `0.1.0-alpha.58`, it took 0.6. An app
with 70 to 270 addresses takes 0.2 to 0.6 seconds, at most 0.05 more than before. A FastAPI app takes at most 0.02 seconds more.

The commands do not change.

**When you update,** `ikarita check` fails until you run `ikarita map`, or commit, one time. The pages of a Django app, and of a
FastAPI app with SQLAlchemy or SQLModel, can get more "Addresses to check". For the other apps, no page of the map changes. Commit
`docs/ikarita/`, `AGENTS.md` and the CI job file together. When you use the comment, commit its job file too. Then each person of the
team needs `0.1.0-alpha.60`. Your descriptions stay.

## `0.1.0-alpha.59` (not published)

This version was not published, because a test of its speed gave no valid result in the check before the release. The page itself was
under the limit. All of it is in `0.1.0-alpha.60`: the tables of SQLAlchemy and SQLModel, and the repair of the addresses of Django.

## `0.1.0-alpha.58`

New since `0.1.0-alpha.57`: **the map follows a request in a FastAPI app.** Before, the map of such an app had its routes,
its files and its services, and a box for each folder at the top. It did not say how a request goes through the code.

**What it shows now:**

- **The first picture** goes from the left to the right, as a request does: the way in, the code that answers, the code that
  asks the database, and the database.
- **The ways in** are the files whose app a program starts, for example `uvicorn.run(…)`, `fastapi run`, a script of
  `pyproject.toml` or a `CMD` of a Dockerfile. With two such programs, the picture shows both. When no file of the
  repository names the program, the first page of the map says so.
- **Follow one address**: the route, the function that answers, the tables that it can read and write, and each file that
  it passes. The map follows routers, `Depends(…)`, methods, and a function that the code gives to another one, for example
  `write(add_note)`.
- **Addresses to check** before you change a file, on its page in `docs/ikarita/` and in Impact.
- **The card of a table**: the place that makes it, its columns, its foreign keys, and the addresses that use it.

**What it does not show yet:** the tables of SQLAlchemy, SQLModel and Django models. The map reads the tables only from the
text of SQL, in the code and in SQL files. An app with such a library gets the way of each request, and the line under its
picture says for example `the tables of SQLModel are not read yet`. When the map cannot read the text of a query, the card
of the address says it too: `The map cannot name the table of 1 query.` Django and Flask do not have the path of a request
yet. [What the map shows for Python](https://ikarita.dev/docs/python).

We tried it on ten public apps. For two of them, SQLite itself said which tables each address uses, while the tests of the
app or a script asked 182 addresses. The map had each table that a query named.

**New for Rust and Go too: the box of a database says `36 of 37 tables`** when a request reaches only some of them. Before,
it had only the first number, and a person who opened the database found more.

**Clearer: the way of an address, for each framework.** The files that the address passes keep their normal light. Before,
their boxes were pale, as if the address did not use them.

**Repaired:**

- In a Python app, a click on a file could open the card of the folder around it, when this file is the first one of the folder.
- Two programs that both have the address `/` have two URLs in the line under the picture, as on their boxes.

**The time:** the map of a large FastAPI app takes longer, because ikarita now reads the body of each function. An app with
564 addresses takes 0.7 seconds and not 0.4, and one with 855 addresses 0.6 and not 0.4. The map of a small app takes at most
0.03 seconds more.

The commands do not change.

**When you update,** `ikarita check` fails until you run `ikarita map`, or commit, one time. The pages of a FastAPI app get
the section "Addresses to check". For the other apps, no page of the map changes. Commit `docs/ikarita/`, `AGENTS.md` and
the CI job file together. When you use the comment, commit its job file too. Then each person of the team needs
`0.1.0-alpha.58`. Your descriptions stay.

## `0.1.0-alpha.57` (2026-12-30)

New since `0.1.0-alpha.55`: **when your routes or your tables are not on the map, you can find out why.** The first page
of a map says what is missing for your own app, the site has a menu on a phone, and the first picture comes sooner.
`0.1.0-alpha.56` was not published, and all of it is here.

**New: the map itself says more.** The list "What the map did not look for" on the first page has a line for:

- the code of a git submodule;
- Go files outside a module, and Rust files outside a Cargo package;
- a Rails app with models, and with no `db/schema.rb` and no `db/structure.sql`;
- a table that a query of an Axum or a Go app names, and that no `CREATE TABLE` of the repository makes.

The last line comes only when the tool is sure, because a wrong line is worse than none. In 26 public repositories, each
line was compared with the code, and none was wrong.

`ikarita map` and `ikarita open` also say in the terminal when git ignores a file with routes or tables, for example
`ikarita: git ignores routes/api.php, so it is not on the map.` That name goes into no file and no shared map.

**New: the page [My routes or my tables are not there](https://ikarita.dev/docs/not-on-the-map).** It has six steps, in
the order in which you can try them. The page of each stack now says at its top what the map shows for it, and what is
left when the map does not follow your framework.

**New: the limits of your own frameworks.** The first page, `docs/ikarita/README.md`, has the list "What the map did not
look for". Each map had the same lines: that it did not look for `SQL tables`, and not for `the difference between a read
and a write`. For most apps, that was wrong: the picture shows the tables, and which code can read or write them. Now
the list comes from the apps of your repository:

- **An app that the map follows** (Laravel, CakePHP, Rails, Next.js, Axum, and Go with net/http, chi, Gin, Echo or
  gorilla/mux) has only its own limits. For example, a Rails app has `which code of a Rails app reads a table, and which
  code writes it`.
- **Other code beside it** has one line, for example `the path of a request, and the tables of a database, outside the
  Laravel app`.
- **A repository with no such app** has two lines: the path of a request, and the tables of a database.

**New: a test proves [the table of the frameworks](https://ikarita.dev/docs/frameworks).** The table says what the map has
for each framework. It was written by hand. Now it comes from the code, and a test makes the map of an example app for
each answer. The table has one more row: which code can read or write a table. No other answer changed.

**New: the menu of [the site](https://ikarita.dev/) on a phone.** In a narrow window, the bar had only `Guide`, `Docs`
and `Install`. The map, `Share` and GitHub had no place. A button `Menu` now opens a list with each of them, and with the
examples. It also works with no script.

**Faster: the first picture.** The page read all its code before it drew the first box. Now the code of the cards, the
ways, the marks and the legend comes after the first picture, or before your first action. The picture of our test map
takes 250 ms in place of 280 ms, measured for a slow computer. It is the same picture.

**Clearer: the map of the link in a pull request comment.** The comment said "2 parts changed", and the map said
"~3 changed". Both were true: the comment counts parts, and the map counts boxes. The map now says it, and it names the
branch that gets the change: `Boxes in this picture, compared with main (d92992e).` Before, it had a full commit number.

**Repaired:**

- Two fast clicks on two rows of the list "Parts" are two clicks. Near the border of two rows, the
  computer can count them as one double click. Then the second file did not show, or the second part opened.
- The card of an app says `1 packaging file`, not `1 packaging`.
- When a part of the page does not start, the page says it. Before, a click did nothing, with no word.

The commands do not change.

**When you update,** `ikarita check` fails until you run `ikarita map`, or commit, one time. In the map, only its first
page changes. Commit `docs/ikarita/`, `AGENTS.md` and the CI job file together. When you use the comment, commit its job
file too. Then each person of the team needs `0.1.0-alpha.57`. Your descriptions stay.

## `0.1.0-alpha.56` (not published)

This version was not published, because its first picture was too slow in the check before the release. All of it is in
`0.1.0-alpha.57`: the limits of your own frameworks, the test of the table of the frameworks, and the double click.

## `0.1.0-alpha.55` (2026-12-29)

New since `0.1.0-alpha.54`: **the site has Docs, with one page for each thing that you look for.**

**New: [Docs](https://ikarita.dev/docs/), beside the guide.** The guide has seven short pages, with one example for each
question. All other details were on nine long pages. You read three of them to learn what the map shows for your
framework. Now there are 27 pages in six groups:

- **Set up:** install, the first map, how it stays current, your agent, update and remove.
- **The map:** the boxes and the lines, the cards, the descriptions, what changed, the impact, and the services.
- **Your stack:** one page for TypeScript and JavaScript, Ruby, PHP, Python, Rust and Go. Each one says what the map shows
  and what it does not show yet.
- **Commands and settings:** each command, each variable, each exit code, and each file that ikarita writes.
- **Sharing and privacy:** a shared link, the comment in a pull request, your own share service.
- **When something is wrong:** the problems with the words that you see on the screen, and the limits.

**Old links still work.** A link to one of the older pages opens the same section at its new place.

**Repaired on the site:**

- Six pictures of the view `Change` showed all boxes strong. Everything that did not change is pale since
  `0.1.0-alpha.54`, and the pictures show it now.
- The texts knew only a mouse and a wheel. They now also say what a finger does on a phone.
- The page on the shapes of the boxes has a picture. It named a shape that does not exist.
- The limits said that the map shows no tables for PHP. It shows them for Laravel and CakePHP.
- The catalog of known services and databases has 85 entries. The site said 82.

The map and the commands do not change.

**When you update,** `ikarita check` fails until you run `ikarita map`, or commit, one time. Commit `docs/ikarita/`,
`AGENTS.md` and the CI job file together. When you use the comment, commit its job file too. Then each person of the team
needs `0.1.0-alpha.55`. Your descriptions stay.

## `0.1.0-alpha.54` (2026-12-29)

New since `0.1.0-alpha.53`: **the comment in a pull request can open the change on the map, and the change stands out.**

**New: a link to the map in the comment of a pull request.** The comment said what changed in words. Now it can also
have the link `See this change on the map`. The reader installs nothing, and the map opens on a phone too. It works for
pull requests on GitHub.

- **It is off at the start.** The owner of a repository turns it on one time: `ikarita comment --on --link`. Commit the
  file that it writes. `ikarita comment --on` turns only the link off.
- **Who can open the map:** each person who can read the pull request. In a public repository, this is everybody. In a
  private one, it is only your team.
- **What is sent:** GitHub sends a locked map to ikarita.dev at each push. ikarita.dev cannot read it, because the key is
  only in the link. With your own share service, add `--service` and its address.
- **How long it works:** 7 days, and the comment says the last day. You cannot delete the map before.
- **With no link,** the comment shows the command that opens the map on your computer, for example
  `ikarita open --since main`. This is so when the link is off, for a pull request from a fork, and when ikarita.dev does
  not answer. The comment never fails because of the link.

More in the docs: [A link to the map in the comment](https://ikarita.dev/docs/pull-request-comment#link).

**New: in the view `Change`, everything that did not change is pale.** Before, all boxes were as strong as the changed
ones, and you had to look for the change. Strong are now the parts that changed and the parts that may be affected. No
box moves, and a pale box is complete again when you point at it or select it. When most parts changed, most boxes stay
strong.

A map that you shared before keeps the page of its version.

**When you update,** `ikarita check` fails until you run `ikarita map`, or commit, one time. Commit `docs/ikarita/`,
`AGENTS.md` and the CI job file together. When you use the comment, commit its job file too. Then each person of the team
needs `0.1.0-alpha.54`. Your descriptions stay.

## `0.1.0-alpha.53` (2026-12-29)

New since `0.1.0-alpha.52`: **a shared map works on a phone.**

**New: a layout for a phone.** A person who opened the link of a map on a phone saw a small part of a page for a
computer, and a tap opened a card outside the screen. In a window under 1024 px the page now has a layout of its own:

- **The map starts at a size that you can read,** with the first box and the box beside it. `Fit` shows the complete map.
- **A tap on a box opens its card from below,** and the box stays visible. `×` closes the card.
- **One finger moves the map from each place,** also from a box. Two fingers make it larger or smaller. A tap near a
  box or near a small row takes it. On a tablet that turns while a finger is on the map, the next taps work.
- **`Parts` opens the list over the complete screen,** with rows for a finger. The colours `ink` and `paper` are at its end.

The layout is on the shared maps, on the maps of the page [Examples](https://ikarita.dev/examples) and in the page of
`ikarita open`, also in a narrow window of a computer. The page of `open --out` keeps the layout of a computer, because
one file cannot load it. A window of 1024 px or more does not change.

**Repaired:**

- **The card of a folder opens the folder on GitHub.** The card of a part that is a folder, for example `controllers/`,
  a package of Go or a crate, said `Read the file on GitHub` and opened one file deep in the folder. Now it says
  `Open the folder on GitHub`. The cards of `views/`, `config/` and `public/` had no button, and have it now.

A map that you shared before keeps the page of its version: share it again to get the layout for a phone.

**When you update,** `ikarita check` fails until you run `ikarita map`, or commit, one time. Commit `docs/ikarita/`,
`AGENTS.md` and the CI job file together. Then each person of the team needs `0.1.0-alpha.53`. Your descriptions stay.

## `0.1.0-alpha.52` (2026-12-29)

New since `0.1.0-alpha.51`: **each name of a file or a folder in a card opens.**

**Repaired:**

- **The files in the card of a folder open.** The card of a folder such as `hooks/` lists its files under `Inside`, and a
  click on them did nothing. Now a click does what it does in the list on the left: the file opens over the map in the
  page of `ikarita open`, and on GitHub on a shared map. A folder in this list opens its card, or shows its files.
- **Other names in the cards open too:** the files and the folders of a change, the file that sets the engine of a
  database, the files behind `+2 more`, and the parts behind `3 more files with no description yet`.
- **The button of a folder says what it does.** It said `Read the file on GitHub`. Now it says
  `Open the folder on GitHub`, and it is not there when the folder is not on GitHub.
- **The sign of a changed file has its full width.** In a full row of the picture, for example `database.yml` with
  `chooses SQLite`, the sign `~` was cut to half.

On a page with no server and no GitHub link, for example for a project on another host, these names stay text.
A map that you shared before keeps the page of its version: share it again to get the links.

**When you update,** `ikarita check` fails until you run `ikarita map`, or commit, one time. Commit `docs/ikarita/`,
`AGENTS.md` and the CI job file together. Then each person of the team needs `0.1.0-alpha.52`. Your descriptions stay.

## `0.1.0-alpha.51` (2026-12-29)

New since `0.1.0-alpha.50`: **a click on a file shows the file.**

**Repaired:**

- **A place in a card opens the file in the map.** In the page of `ikarita open`, a click on a place such as
  `app/store.js:5` went to GitHub. For a private repository this can be only an error page. Now the text opens over the
  map, at this line, and the line has a mark. Escape or Back returns to the card. A click with Cmd, Ctrl or the middle
  button still opens GitHub, and the open file has the link `On GitHub`. Both exist only when the commit is on GitHub.
- **A file of the list opens on a shared map too.** A click on a file such as `README.md` showed only
  `To read a file, run "ikarita open"`. Now it opens the file on GitHub in a new tab, when the map knows the address, and
  the row has the sign `↗`. The card of a part has `Read the file on GitHub`. The same is true for the maps of the page
  [Examples](https://ikarita.dev/examples) and for the page of `open --out`. A shared map of a repository with no
  GitHub link, for example on another host, still says how to read the file.
- **In a short file, the line next to the numbers goes to the bottom of the page.** It stopped in the middle.

A shared map and a page in a file still hold no text of a file. A map that you shared before keeps the page of its
version: share it again to get the links.

**When you update,** `ikarita check` fails until you run `ikarita map`, or commit, one time. Commit `docs/ikarita/`,
`AGENTS.md` and the CI job file together. Then each person of the team needs `0.1.0-alpha.51`. Your descriptions stay.

## `0.1.0-alpha.50` (2026-12-28)

New since `0.1.0-alpha.49`: **the card shows the description of a part again, and the map reads Next.js and React files that it could not read completely.**

**Repaired:**

- **The card hid the text below "What it does".** Since `0.1.0-alpha.48`, the description of a part and
  its facts were cut in the card. Now the complete text shows. A link to a map that you shared with
  `0.1.0-alpha.48` or `0.1.0-alpha.49` still shows the cut text: share the map again.
- **A route file could lose its URL.** This happened when its function has an SQL query with a type, for example
  `` prisma.$queryRaw<Room[]>`SELECT …` ``. The map also lost the tables and the services that the function uses.
  Other TypeScript files with such a query, for example server actions, lost the same facts. Now the map reads
  this form. In a public project with 7 400 parts, it reads 114 more files completely.
- **A file `route.tsx` or `route.jsx` was not a route.** Now its URL is on the map. Such a file often makes the
  picture that a link shows.
- **A component with an `&` in its text lost what it uses,** for example `Save & Close`: the addresses that it
  asks, and its tables and services. In three public projects, 10 files had this. Now the map reads them completely.
- When a part of a file still cannot be read, the route stays on the map, and the path of the request says
  `The map cannot read a part of route.ts, and this code uses it.` This still happens with an `&` in an
  attribute, for example `href="/x?a=1&b=2"`.

**When you update,** `ikarita check` fails until you run `ikarita map`, or commit, one time. The map of a
TypeScript or JavaScript app can then show more URLs, tables and services. Commit `docs/ikarita/`, `AGENTS.md`
and the CI job file together. Then each person of the team needs `0.1.0-alpha.50`. Your descriptions stay. A link
to a map that you shared before opens as before.

## `0.1.0-alpha.49` (2026-12-28)

New since `0.1.0-alpha.48`: **in a large repository, a commit and `ikarita open` are much faster.**

**You wait less.** We measured what a person waits for, in seconds, on a Mac with an Apple M5 (10 cores,
32 GB). Each number is the median of three rounds.

| | Excalidraw, before | Excalidraw, now | 10 000 files, before | 10 000 files, now |
| --- | --- | --- | --- | --- |
| `git commit` | 1.0 | 0.3 | 11.1 | 1.2 |
| `git commit`, with a change that you did not stage | 1.2 | 0.5 | 12.9 | 3.0 |
| `ikarita map`, when nothing changed | 1.0 | 0.3 | 10.2 | 1.2 |
| `ikarita open`, the first time | 2.0 | 0.9 | 19.0 | 5.3 |
| `ikarita open`, again | 1.0 | 0.4 | 9.2 | 1.5 |
| `ikarita open`, after a commit | 2.0 | 0.4 | 19.1 | 1.6 |

- Excalidraw is a public project with about 850 TypeScript and JavaScript files. "Before" is
  `0.1.0-alpha.48`.
- The repository with 10 000 TypeScript files is not a real project: we made it for this test. "Before" is
  `0.1.0-alpha.47`.
- In a small repository, you see little difference. On a computer with fewer cores, the first run gains less.

**Why it is faster:**

- In a large repository, up to eight processes read the code at the same time.
- ikarita keeps the result of each file that it read. The next run reads again only the files that changed.
  Go is the exception: each run reads the Go packages again.
- While you read the page of `ikarita open`, ikarita prepares the map for the next `open`.
- The hook gives git only the map files that changed.

The map is the same as before. We compared the two versions on 205 test repositories and public projects:
each map has the same bytes.

**What ikarita keeps on your computer.** Nothing of this is in a commit, and nothing leaves your computer.
You can delete both at any time; the next run is then slower, one time.

- The results are in the folder `.git/ikarita` of each repository. They have at most 128 MB for each
  repository; above it, the oldest ones go. The results of the 10 000 files need about 14 MB.
- One small file with a random number is in the cache folder of your user:
  `~/Library/Caches/ikarita/secret` on macOS, `~/.cache/ikarita/secret` on Linux. ikarita signs the files
  that it keeps with this number. It is no password.

**Security: the open point of `0.1.0-alpha.47` is repaired.** A `.git` folder from somebody else could hold
a wrong map of an earlier commit, and the view of the changes then showed a wrong text. Now ikarita uses only
the kept files that have your signature. All others count as missing.

**What it costs:**

- The first run uses more of the processor, for a shorter time: 13 seconds of processor time in place of
  10.6 for the 10 000 files, and 1.2 in place of 0.8 for Excalidraw. The added processes have a low
  priority, so that your other programs go first.
- The first run can use more memory. The largest process has 861 MB in place of 811 MB for the 10 000 files,
  and 74 MB in place of 40 MB for Excalidraw. A repository that we made to use the most memory took 2.2 GB
  for two seconds, in place of 0.5 GB.
- The map for the next `open` is one more run, in the background. For the 10 000 files it took 3 to 5
  seconds and up to 690 MB. It stops when you close `ikarita open`.

**Repaired:**

- **Git ignored pages of the map, and then no commit updated it.** This happened when your `.gitignore` has a
  rule such as `lib/` or `build/`, and an app has a folder of that name. The usual `.gitignore` for Python has
  such rules. Each commit said `the map was not updated: "git add" failed`, and `ikarita check` failed in CI.
  Now ikarita writes one more file, `docs/ikarita/.gitignore`, so that git takes each page. Your next commit, or
  `ikarita map`, repairs the map. When you ignore the whole folder `docs/ikarita/`, ikarita changes nothing
  there, and the message names your rule.
- **The box of an app said `1 page` for an app with many pages.** This was in the first picture of a repository
  with several programs, in `0.1.0-alpha.48`. It showed the number of kinds of pages. Now it shows the number
  of pages, and their first URLs, for example `7 pages · /dashboard, /login …`.

**Also new:**

- When an agent runs `ikarita open`, the page does not wait for the dates of the descriptions any more. A card
  can then say `The age of the description was not ready for this page.` Load the page again to see the date.
- On a Linux computer with no desktop, the page of `ikarita open` came five seconds late. Now it comes at once.

**When you update,** `ikarita check` fails until you run `ikarita map`, or commit, one time. Commit
`docs/ikarita/`, `AGENTS.md` and the CI job file together. Then each person of the team needs
`0.1.0-alpha.49`. Your descriptions stay. A link to a map that you shared before opens as before.

The first run after the update reads all the code. ikarita also does not use the time of your last look from
an older version. So the first `ikarita open` can compare with another commit than you expect; the page says
which one. From the second `open` on, it is as before.

## `0.1.0-alpha.48` (2026-12-28)

New since `0.1.0-alpha.47`: **a repository with several programs has a first picture that you can read,
and an open folder shows how its files work together.**

**A repository with several programs.** Before, the first picture showed closed boxes, and you had to
select a program before you saw how it works. Now:

- Each program has a row that says how you reach it: its URLs, its command, its pages or its jobs.
- Each library says how many programs and libraries use it.
- The tables and the services outside are below, with the programs that ask them.
- A long list ends with a row such as `+18 more`. A click on it shows all.

**An open folder tells the flow, in Next.js and Rails apps.** Before, an open folder showed boxes with
the same words on many lines. Now the picture goes from the left to the right:

- At the left: the URLs and the files that use this folder.
- In the middle: its files, each one with its URL, or with the tables that it reads or writes.
- At the right and below: the folders, the tables and the services that it uses.
- The files that do the most are first. In a folder with many files, a click on the last row, for example
  `+8 more`, shows all of them, in columns.

The other stacks come in later versions: Laravel, Rust, Go, Python, CakePHP, other Ruby programs and other
TypeScript or JavaScript code. Until then, an open folder of such an app shows the same picture as before.

**The card has each relation.** The picture leaves some lines out, so that you can read it. The card of a
part has all of them.

**Also new:**

- The box of a database shows the end of a long path, for example `chosen in …/pyproject.toml`. Before,
  the border of the box cut the path.
- The page of most apps is a smaller file. We measured ten public projects: eight are 9 to 31 % smaller,
  one is the same, and one small app is 3 % larger.
- On a phone, the list `Parts` is closed when the page opens, so that you see the map first.
- The site has a page [Examples](https://ikarita.dev/examples), with the maps of five public projects:
  Campfire, Miniflux, Laravel.io, the Next.js SaaS Starter and docs.rs. These projects have no relation to
  ikarita.

**A commit with no visible output updates the map too.** When a script or an agent threw away the
output of `git commit` or of ikarita, the map was not updated and there was no message. Now the work
is done.

**When you update,** `ikarita check` fails until you run `ikarita map`, or commit, one time. Commit
`docs/ikarita/`, `AGENTS.md` and the CI job file together. Then each person of the team needs
`0.1.0-alpha.48`. Your descriptions stay. A link to a map that you shared before opens as before.

## `0.1.0-alpha.47` (2026-12-28)

New since `0.1.0-alpha.46`: **you can look behind the card, follow a URL from the card of its page, and
close the legend.**

**Look behind the card.** The card on the right covers a part of the map, and `Close` also removed the
green lines of the selected part. Now the button `Fold the card` makes the card one line:

- The selection, the green lines, the followed URL, the zoom and the place of the map stay.
- A click on another box shows its name in the line, and the card stays folded.
- `Show the card` brings the card back at the same place of its text. After `Close`, Escape or a click
  on the empty map, the next card is complete.
- The card of a followed URL and the card of a commit fold too.

**Follow a URL from the card of its page.** To follow a URL means to see only the boxes and the lines
that it uses. Before, only a thin line under the URL said that you can click it.

- In `Entry points and pages`, each URL is now a button, for example `Follow /bikes`. The card of the
  page has it, and the card of its folder. ikarita can follow the URLs of Next.js, CakePHP, Laravel and
  Axum apps. For each other framework the URL stays a text.
- In `All routes`, the URL has a line under it, and the name of its file is smaller and quiet.

**Close the legend.** Before, only a second click on `Legend` or the Escape key closed the panel, and
nothing said so. Now:

- The panel has a button `Close`. It stays in view when the list of the marks scrolls.
- A click on the map closes the panel too, and does its usual work: it selects a box, or removes the
  selection. The panel stays when you drag the map, zoom, or click in the panel.
- In a window that is narrower than 1024 px, for example on a phone, the complete panel is in the
  window. Before, a part of it could be outside.

All this is the same in the page of `ikarita open`, in the file of `ikarita open --out` and in a map that
you share from this version. The second click on `Legend` and the Escape key work as before.

**Security: please update.** All older versions have these faults, `0.1.0-alpha.46` too. We know of no use
of them.

- **A repository that you got with its `.git` folder** (for example in an archive or on a shared disk)
  could make `ikarita open` write or delete files outside of the repository, with your rights. It could
  also make a command wait and never end, or read a file outside and then stop with an error. Now ikarita
  follows no link below the git folder, and only you can read the files that it keeps there.
- **A normal `git clone`** is affected in one case that we know: you set `core.hooksPath` to a folder of
  the repository, that folder is a link, and you run `ikarita hooks`. ikarita then wrote its hooks in the
  folder that the link names. Now it writes nothing there and gives you the lines to add. We also tested
  a link in the place of each other file that ikarita writes: nothing changed outside of the repository.
- In the page, a link to the code could lead to another repository on GitHub, when the `.git` folder came
  from somebody else. Now such a place is only text.

One thing is not repaired yet: a `.git` folder from somebody else can hold a wrong map of an earlier
commit, and the view of the changes then shows a wrong text. It is only text. When you do not trust the
person, use `git clone`.

If you made `.git/ikarita` or its folder `cache` a link yourself, ikarita does not use it any more, and
`ikarita open` is slower. Links in your home folder, for example `~/.claude`, work as before.

### When you update from `0.1.0-alpha.46`

Only the version changes in your map.

- CI installs the version that the CI job file names. So CI stays on
  `0.1.0-alpha.46` until you commit the new map.
- With `0.1.0-alpha.47`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`, `AGENTS.md`
  and each CI job file of ikarita together.
- Your descriptions stay as they are.
- Then each person of the team needs `0.1.0-alpha.47`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- A link that an older ikarita shared still opens, with the view of its
  own version. The map data keeps format 10 (`ikarita map --json`).

An update from an older version also brings what each version below changed.

## `0.1.0-alpha.46` (2026-12-27)

New since `0.1.0-alpha.45`: **a comment in each pull request says what changed and which URLs to
check.** It is for the person who reads the pull request and does not have ikarita.

**What the comment says**, for a real change of [lobsters](https://github.com/lobsters/lobsters)
(`5da42d7`):

```text
3 parts changed. 2 of 181 URLs use them.

Changed part                       URLs that use it
app/models/search.rb                              2
app/models/search_parser.rb                       2
app/views/search/index.html.erb                   2

Check these URLs.
- /search
- /search/:q
```

- It also names new URLs, URLs that ikarita no longer finds, and, for Axum, CakePHP and Laravel, what
  a URL does now, for example `It can now write notices`.
- For Axum, CakePHP and Laravel, the first sentence counts the URLs that run the changed code. For the
  other frameworks it counts each URL that uses a changed file, so the number can be high.
- When ikarita does not know the URLs, the comment says so. It never says that a change is safe.
- ikarita uses no LLM for it: each word comes from the code or from the descriptions that you or your
  agent wrote.

**How to turn it on and off:**

- The comment is off. `ikarita comment --on` writes `.github/workflows/ikarita-comment.yml`; commit it.
  To turn the comment off, delete this file.
- Each pull request gets one comment, and each push updates it. When a push leaves nothing to say, the
  comment says `No part of the app changed.`
- For a pull request from a fork, the text is in the summary of the job, not in a comment.
- The job that reads the code cannot write. The job that writes the comment never has the code. [What a
  hostile pull request can still do](https://github.com/ikarita-dev/ikarita/blob/main/docs/spec/37b-comment-command.md).

**Which hosts:** the file is only for GitHub. On GitLab, Forgejo, Gitea, Bitbucket and each other
host, `ikarita comment --since <branch>` prints the text as Markdown, and your own job can post it.
`--short` leaves out the closed lists, and `--json` gives the same facts.

**Not tested yet:** no comment was written on the real GitHub before this version. The tests run the two
jobs with a stand-in for GitHub on the same computer. GitHub Enterprise Server is not tested.

**Two repairs of the map:**

- In a Rust app with Axum, the map did not have the routes of `.route_with_tsr` of `axum-extra`, and
  did not say it. In [docs.rs](https://github.com/rust-lang/docs.rs), the map had 44 URLs and now has 80.
  When the app has a route call that ikarita does not know, for example `.typed_get`, the number of
  the URLs has `more are not read` beside it.
- In Change, the card of an app could say two times that no address uses it. Now it says it one time.

**A repair for all commands that only read:** `ikarita open`, `comment`, `check` and `map` could write
the index of git (`.git/index`), for example after an editor saved a file with no change. A `git add`
at the same moment could then stop with `Unable to create '.git/index.lock': File exists`. The older
versions have this fault too. Now ikarita leaves the index as it is.

**Security: please update.** All older versions have these faults. We know of no use of them.

- **A repository that you got with its `.git` folder** (for example in an archive or on a shared disk)
  could run its own programs when you used ikarita in it. A normal `git clone` does not copy these
  settings. Now a command that only reads starts no program of the repository and uses no network. A
  commit still runs your hooks and filters.
- **When your `PATH` has a folder of the repository**, a relative one or an absolute one, a commit or a
  merge could run a file of the repository with the name `ikarita`. `npm run`, for example, adds
  `node_modules/.bin`. `ikarita` itself could also run a file with the name `git`, `go` or `open` from an
  absolute one. Now these folders do not count. The next `ikarita map` writes the hooks and the merge
  driver again. If you put the line of ikarita in a file of husky, lefthook or pre-commit, run
  `ikarita hooks`: it gives you the new line.
- **A repository from somebody else** could have a link in the place of `ikarita.toml` or of a
  description, and the map then used the text of a file outside of the repository. ikarita no longer
  follows such a link.
- A very large manifest or changed file could use all the memory. Now a manifest has a limit of 10 MB,
  and ikarita says when it does not read one.
- `.gitattributes` could name the merge driver of ikarita for a page that is not in `docs/ikarita/`, and
  a merge then lost the change of the other branch.

Two things that you can see: in a clone with `--filter` (a partial clone), `ikarita open` and
`ikarita comment` do not download old files any more, and say which command gets them. And with a git
filter, for example Git LFS, a file that a program wrote again with no change can show as changed until
your next `git status`.

### When you update from `0.1.0-alpha.45`

In most maps only the version changes. In an app with Axum and `axum-extra`, the new routes are on
their pages: in docs.rs, 44 of 268 pages change. You get no comment and no new file before you run
`ikarita comment --on`.

- CI installs the version that the CI job file names. So CI stays on
  `0.1.0-alpha.45` until you commit the new map.
- With `0.1.0-alpha.46`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`, `AGENTS.md`
  and the CI job file together.
- After you turn the comment on, each later update changes the version in the two CI job files.
- The first `ikarita map` prints that it installed the git hooks and set the merge driver again.
- Your descriptions stay as they are.
- Then each person of the team needs `0.1.0-alpha.46`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- A link that an older ikarita shared still opens, with the view of its
  own version. The map data keeps format 10 (`ikarita map --json`).

An update from an older version also brings what each version below changed.

## `0.1.0-alpha.45` (2026-12-27)

New since `0.1.0-alpha.44`: **the first picture of an app starts at the right place, and its numbers of
URLs are true.**

**What was wrong:**

- In a CakePHP or Laravel app, the place with the most routes was the start of a request. This could
  be a plugin, and the box had the number of the URLs of the whole app.
- In a Rust or Go app that uses a router that ikarita does not read, the picture said a small number
  of URLs with no warning. You could believe that the app has no more.

**What the picture does now:**

- A request starts at the main file of the routes: `config/routes.php`, `routes/` or
  `config/routes.rb`.
- Each box says only the number of the URLs that its own files declare. The card of the routes still
  lists all, and says how many are in other files.
- A second arrow `request` goes to a large folder of plugins. The app loads a plugin, and the plugin
  adds its own routes. When you follow one address, or select one commit, only the right arrow stays
  bright.
- `more are not read` is beside the number when the app also uses a router that ikarita does not read.

**Public apps, before and now:**

| App | Before | Now |
| --- | --- | --- |
| [cakephp-sandbox](https://github.com/dereuromark/cakephp-sandbox) | `377 URLs` on the class of a plugin | `32 URLs` on `config/routes.php`, `344 URLs` on `plugins/` |
| [foodcoopshop](https://github.com/foodcoopshop/foodcoopshop) | `146 URLs` on `routes.php` | `76 URLs` on `routes.php`, `70 URLs` on `plugins/` |
| [passbolt_api](https://github.com/passbolt/passbolt_api) | `217 URLs` on `routes.php` | `47 URLs` on `routes.php`, `170 URLs` on `plugins/` |
| [crates.io](https://github.com/rust-lang/crates.io) | `5 URLs in 1 file` | `5 URLs · more are not read` |
| [memos](https://github.com/usememos/memos) | `10 URLs in 5 files` | `10 URLs · more are not read` |

In cakephp-sandbox, one of the 377 was no address: it was a page of a JavaScript library.

**Two more repairs:**

- A long reason in a small box at the side ended with `…`. Now you can read all of it.
- In a Laravel app with Livewire, the end of `Addresses to check` also names a component whose class
  and Blade file both have code. Before, only the guide said it.

**What the map still does not know:**

- The routes of a router that it does not read, for example `utoipa-axum` in crates.io. It says only
  that there are more.
- An address that your code gives to a function of its own, which sends the request. In
  [miniflux](https://github.com/miniflux/v2), Notion and Raindrop have no box for this reason. Each
  map now says this limit.
- A folder of plugins that is a small box at the side has its number of URLs, and no arrow. This is so
  in foodcoopshop and passbolt_api.

### When you update from `0.1.0-alpha.44`

The list of what the map does not know has one more line in each committed map. In an app
with the picture of a request, for example CakePHP, Laravel or Next.js, the number of the URLs of the
way in can change too. In cakephp-sandbox, 4 of 373 pages change.

- CI installs the version that the CI job file names. So CI stays on
  `0.1.0-alpha.44` until you commit the new map.
- With `0.1.0-alpha.45`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`, `AGENTS.md`
  and the CI job file together.
- Your descriptions stay as they are.
- Then each person of the team needs `0.1.0-alpha.45`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- A link that an older ikarita shared still opens, with the view of its
  own version. The map data keeps format 10 (`ikarita map --json`).

An update from an older version also brings what each version below changed.

## `0.1.0-alpha.44` (2026-12-27)

New since `0.1.0-alpha.43`: **a Livewire component of a Laravel app has its addresses to check.**

**What was wrong:** a page of a Laravel app can hold a component of Livewire, for example a like
button. The map did not know the tag of the component. So its card said "The map found no route that
uses it", and you could believe that no page shows it.

**What it does now:** the map follows the name of a component to its class and its view.

- In a page: `<livewire:like-article />` and `@livewire('like-article')`.
- In a route: `Route::livewire`, `Volt::route`, and a route that names the class.
- Also a name that your code registers with `Livewire::component`.

**Two public apps, before and now:**

- [laravel.io](https://github.com/laravelio/laravel.io), a forum: 0 of 9 components had addresses to
  check. Now all 9 have them. For example, `LikeArticle.php` has `GET /articles/{article}`.
- [larapaper](https://github.com/usetrmnl/larapaper), an app for screens: 1 of 63 routes had a page.
  Now 24 have one.

**What a click starts is `approximate`.** A page always runs `render` and `mount` of its component.
It runs a method such as `like` only when a person clicks. So the way of the address does not say
that the page writes a like.

**What the map still does not know:**

- The PHP code of a component in a Blade file. When a model that only this code uses changes, the
  address is missing.
- A component with a class and a Blade file that both have the code. The map does not guess which one
  runs. In larapaper this is `/dashboard`: it still has no page, and `DeviceDashboard.php` has no
  address.
- The layout of a component, and a component name that the code makes.

In an app with Livewire, the end of `Addresses to check` says that the list can miss an address.
We compared two public apps with Livewire 4. For Livewire 2 and 3 we have only test examples.

### When you update from `0.1.0-alpha.43`

In the committed map of a Laravel app with Livewire, the pages of the components and of the parts
that they use change. In each other repository, only the version changes.

- CI installs the version that the CI job file names. So CI stays on
  `0.1.0-alpha.43` until you commit the new map.
- With `0.1.0-alpha.44`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`, `AGENTS.md`
  and the CI job file together.
- Your descriptions stay as they are.
- Then each person of the team needs `0.1.0-alpha.44`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- A link that an older ikarita shared still opens, with the view of its
  own version. The map data keeps format 10 (`ikarita map --json`).

An update from an older version also brings what each version below changed.

## `0.1.0-alpha.43` (2026-12-27)

New since `0.1.0-alpha.42`: **the map that your agent opens says why the code changed.** When your
agent opens the map, you now see the list of commits, the reasons and what is different, as in
your terminal.

**What was wrong:** with an agent or a script, `ikarita open` made a page in a file. This page
cannot ask for the commits, so Change had only colours. You had to run the command again in a
terminal, and nothing said so.

**What it does now:** a small server stays on your computer after the command.

- It listens only on `127.0.0.1`, and it sends nothing to another computer.
- It stops by itself 30 minutes after you close the last page. The sleep of the computer does not
  count.
- To stop it now, run the `kill` command that `ikarita open` prints.
- Each repository has one such server. A new `ikarita open` of an agent replaces it, and never stops
  the one in your terminal.
- When the server stopped, the map still works. A place that needs the server says it in one line.

`ikarita open --json` has two new keys, `address` and `server`. The key `page` is the file, as before;
it is `null` when the server has the page and the file cannot be written.

**When the map is still a file:** when a sandbox blocks the server, or when no browser opens in 10
seconds, for example on a computer in the cloud. Nothing continues then. The page says that it has no
list. When your agent has a sandbox, allow it to run `ikarita open`.

**A repair for a computer with more than one account.** While `ikarita open` ran in a terminal, each
account of the same computer could ask the server for the map, read the files of the repository, save
a description and share the map. This was so in each version with the local server. Now the map is
only at an address with a secret, which your command prints. Each other address gives a page with
no data. Another computer could never ask this server.

**Each command can be a little faster.** After a call of `git` or `go`, ikarita could wait 20 ms for
nothing. It happened by chance, in each version until now, and a command makes many such calls.

**No click and no key is lost.** When the list of the changes came late, a click on Commit could do
nothing, and the next keys in a description could go nowhere. Now neither is lost.

**A new map keeps its address.** When your browser kept a connection that it did not use, the next map
of your agent could start at another address. Then the open page did not say that a new map is there.

**What you can notice:** an open page of an older server does not open the new map. Use the page that
opened last. A bookmark of `http://127.0.0.1:4317/` does not work any more.

### When you update from `0.1.0-alpha.42`

In the committed map, only the version changes.

- CI installs the version that the CI job file names. So CI stays on
  `0.1.0-alpha.42` until you commit the new map.
- With `0.1.0-alpha.43`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`, `AGENTS.md`
  and the CI job file together.
- Your descriptions stay as they are.
- Then each person of the team needs `0.1.0-alpha.43`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- A link that an older ikarita shared still opens, with the view of its
  own version. The map data keeps format 10 (`ikarita map --json`).

An update from an older version also brings what each version below changed.

## `0.1.0-alpha.42` (2026-12-27)

New since `0.1.0-alpha.41`: **right checks for Ruby on Rails.** The older versions could show a
sign-in check on an address that is open to all. A person could then believe that the address is
protected.

**What was wrong:** in "Addresses to check", the map did not see each form in which a controller
skips a callback. So it named the code of a check for addresses that never run it.

| Public app | Open actions with a sign-in check on the map before | The form that the map did not see |
| --- | --- | --- |
| [gumroad](https://github.com/antiwork/gumroad) | 33 | a list of actions with a name, for example `except: PUBLIC_ACTIONS` |
| [fizzy](https://github.com/basecamp/fizzy) | 31 | `allow_unauthenticated_access` with no options |
| [once-campfire](https://github.com/basecamp/once-campfire) | 15 | the same |

In [discourse](https://github.com/discourse/discourse), 4 more open actions had such a check. The
opposite was wrong too: in fizzy, 23 actions did not show the check that refuses an outside
app.

**Two more repairs for Rails:**

- An action that always answers with JSON or a file no longer shows a page that it never shows.
- A view that is only for JSON no longer hides the page or the stream of its action.

**What stays "approximate":** a skip with a condition (`if:`), and a list of actions that the app
makes when it runs. The map cannot prove these, so it does not say that the check is there for sure.

### When you update from `0.1.0-alpha.41`

The committed map changes one time. For a Rails app, some lines of the addresses to check
can change. For each other repository, only the version changes.

- CI installs the version that the CI job file names. So CI stays on
  `0.1.0-alpha.41` until you commit the new map.
- With `0.1.0-alpha.42`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`, `AGENTS.md`
  and the CI job file together.
- Your descriptions stay as they are.
- Then each person of the team needs `0.1.0-alpha.42`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- A link that an older ikarita shared still opens, with the view of its
  own version. The map data keeps format 10 (`ikarita map --json`).

An update from an older version also brings what each version below changed.

## `0.1.0-alpha.41` (2026-12-27)

New since `0.1.0-alpha.40`: **right addresses for Rust.** In an app with Axum, the map could
show an address that the app does not have, or show an address without its first part. A person who
follows a wrong address reads the wrong code.

We looked at two large public repositories:

| | Addresses on the map before | Removed: wrong or without their start | Added | Now |
| --- | --- | --- | --- | --- |
| [windmill](https://github.com/windmill-labs/windmill) | 1 060 | 44 | 23 | 1 039 |
| [openobserve](https://github.com/openobserve/openobserve) | 2 533 | 13 | 22 | 2 542 |

- **The first part is there.** The map of openobserve said `GET /dex_login`; the address is
  `GET /config/dex_login`. The map of windmill said `GET /drive/files`; the address is
  `GET /api/w/{workspace_id}/native_triggers/google/drive/files`.
- **Addresses that do not exist are gone.** windmill has many kinds of triggers, and each kind has
  its own routes. The map gave the routes of one kind to the others.
- **When ikarita does not know the start of an address, it says so.** The map shows `GET /…` and
  not `GET /`, and the card of the address says it in one sentence. "What the map did not look
  for" names its place in the code.

The map now follows a router that comes from a trait, from a tuple, through `nest_service` or from
a second version of a function with `cfg`. We compared 20 addresses of each of the two
repositories with the code by hand, and all 40 were right.

**Not right yet:** a route behind a condition on a type (`if T::CONSTANT`) shows for each type.
In windmill, 7 addresses are wrong for this reason, and the map names the place of the condition.

### When you update from `0.1.0-alpha.40`

The committed map changes one time. For a repository with Axum, some addresses can change. For
each other repository, only the version changes.

- CI installs the version that the CI job file names. So CI stays on
  `0.1.0-alpha.40` until you commit the new map.
- With `0.1.0-alpha.41`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`, `AGENTS.md`
  and the CI job file together.
- Your descriptions stay as they are.
- Then each person of the team needs `0.1.0-alpha.41`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- A link that an older ikarita shared still opens, with the view of its
  own version. The map data keeps format 10 (`ikarita map --json`).

An update from `0.1.0-alpha.39` can give a repository with Rust its first map: see the
[README of 0.1.0-alpha.40](https://github.com/ikarita-dev/ikarita/blob/v0.1.0-alpha.40/README.md#status).
An update from `0.1.0-alpha.38` can change some lines of a Next.js app: see the
[README of 0.1.0-alpha.39](https://github.com/ikarita-dev/ikarita/blob/v0.1.0-alpha.39/README.md#status).
An update from `0.1.0-alpha.35` or older changes more, for example the pages of a
Rails app: see the
[README of 0.1.0-alpha.36](https://github.com/ikarita-dev/ikarita/blob/v0.1.0-alpha.36/README.md#status).

## `0.1.0-alpha.40` (2026-12-27)

New since `0.1.0-alpha.39`: **a repository with Rust gets a map, also with no Rust on your
computer.** And one broken file does not stop the map of the complete repository any more.

**Before,** ikarita asked `cargo` which crates there are. When `cargo` refused one `Cargo.toml`,
you got no map at all: for example for a feature of a nightly Rust, or for a toolchain that is
not installed. Of 22 public repositories with Rust that we tried, 9 had no map.

**Now ikarita reads each `Cargo.toml` itself.** All 22 have a map, for example
[windmill](https://github.com/windmill-labs/windmill),
[quickwit](https://github.com/quickwit-oss/quickwit) and
[bevy](https://github.com/bevyengine/bevy). ikarita runs no `cargo` and installs nothing, and the map is
the same on each computer.

**One broken `Cargo.toml`, `go.mod` or Wrangler file takes only its own parts from the map:**

- The terminal names the file, the line and the reason, and what is missing. `ikarita check` does
  not fail for it:

  ```text
  ikarita: cannot read tools/gen/Cargo.toml:4 (a conflict of git), so its crate is not on the map. Repair the file, and it comes back.
  ```

- The page names the file too. In `Change`, the missing parts are not "removed", and after
  the repair they are not "new". The list `Addresses to check` says that it can be incomplete.
- The descriptions of the missing parts stay.

A manifest that is broken in another way than its text, for example a dependency that does not
exist, does not change the map: ikarita does not check your build.

**Fixed:**

- **The order of `members` in a `Cargo.toml` changes no address.** With another order, a route of
  Axum could get a second address that the app does not have, or be in another app.

### When you update from `0.1.0-alpha.39`

The committed map changes one time, and only its version. A repository that had no map before
gets its first one.

- CI installs the version that the CI job file names. So CI stays on
  `0.1.0-alpha.39` until you commit the new map.
- With `0.1.0-alpha.40`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`, `AGENTS.md`
  and the CI job file together.
- Your descriptions stay as they are.
- Then each person of the team needs `0.1.0-alpha.40`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- A link that an older ikarita shared still opens, with the view of its
  own version. The map data keeps format 10 (`ikarita map --json`).

An update from `0.1.0-alpha.38` can change some lines of a Next.js app: see the
[README of 0.1.0-alpha.39](https://github.com/ikarita-dev/ikarita/blob/v0.1.0-alpha.39/README.md#status).
An update from `0.1.0-alpha.35` or older changes more, for example the pages of a
Rails app: see the
[README of 0.1.0-alpha.36](https://github.com/ikarita-dev/ikarita/blob/v0.1.0-alpha.36/README.md#status).

## `0.1.0-alpha.39` (2026-12-26)

New since `0.1.0-alpha.38`: **in a Next.js app, you can follow one address.** Before, a click on
an address only selected its code.

Click the box of the folder with the pages, for example `app/`. Its card lists all addresses:
click one, or paste a URL. The boxes that are not on the way become quiet, and the card says the way in
numbered steps, each with its file and line:

- the page, then each server action and each API route that the page asks, one step for each;
- in each step, the tables that it can read and write, and the services that it can call, for
  example Stripe or the e-mail server, with the functions between;
- with NextAuth or Better Auth, what the library runs at a sign-in or a sign-up: the e-mail that
  it sends and the tables that the app gives to it.

**The card does not hide what it does not know:**

- `Perhaps` says that the code does not prove a step. In the picture, the line to a box is
  dashed when each step that uses it says `Perhaps`. This is now the rule for CakePHP, Laravel
  and Axum too.
- A sentence names each gap, for example a package of your repository that the map does not
  follow.
- The last line of the way names the packages that get a key, an address or a value of the
  environment, and that the way does not follow, for example `@axiomhq/js`.

**It works best with Prisma or Drizzle in the app itself.** With Supabase, with SQL text, or with
the database in another package of the repository, the way has mostly gaps, and the card says
it. The table in [Known limits](https://github.com/ikarita-dev/ikarita/blob/v0.1.0-alpha.39/README.md) has each case.

**Fixed:**

- In a Rust or Go app with more than 12 helpers, a click on Change could do nothing, or stop
  before the end of the motion. This was in each version from `0.1.0-alpha.30`. Change opens
  now, and it also shows a new or removed use of a helper that `+N more` hides.
- A click on Change did nothing either when a database changed and its description did not,
  for example in a Rails app. Now the box of the database says `description not updated`.
- When you follow an address, each part of its way is beside the card. Before, the end of a line
  could be under the card, and the picture was smaller than it had to be. This is for CakePHP,
  Laravel and Axum too.
- In a Next.js app, a call of another library was read as a query when its name was the one
  of a Drizzle table: `stripe.checkout.sessions.create` was a write to the table `sessions`.
  The picture had a line from this file to the database. Both are gone.
- In a repository with a Next.js app and an app of another framework, the card of a commit
  that changes both could say `No address uses another table, service or page.` ikarita does
  not compare the addresses of Next.js yet, so the card does not say it any more.
- The list `All routes` of a Next.js, Axum or Go app said that each address has no page, also
  for the address of a page. The map does not know the page there, so the list does not say it.

### When you update from `0.1.0-alpha.38`

The committed map changes one time. Most apps get only the new version in it. In a Next.js app
also these lines can change: a false line to the database goes (see "Fixed"), and an address
that was `approximate` for a file can be sure now.

- CI installs the version that the CI job file names. So CI stays on
  `0.1.0-alpha.38` until you commit the new map.
- With `0.1.0-alpha.39`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`, `AGENTS.md`
  and the CI job file together.
- Your descriptions stay as they are.
- Then each person of the team needs `0.1.0-alpha.39`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- A link that an older ikarita shared still opens, with the view of its
  own version. The map data keeps format 10 (`ikarita map --json`).

An update from `0.1.0-alpha.35` or older changes more, for example the pages of a
Rails app: see the
[README of 0.1.0-alpha.36](https://github.com/ikarita-dev/ikarita/blob/v0.1.0-alpha.36/README.md#status).

## `0.1.0-alpha.38` (2026-12-26)

New since `0.1.0-alpha.37`: in a Next.js app, the first picture shows which file signs people
in, which one sends the e-mails and which one takes payments. And `ikarita open` in a terminal
shows the page before the dates of the descriptions are ready. A broken file no longer removes
your descriptions: see "Fixed".

**The folder of the helpers of a Next.js app is open when it hides a way.** Before, `lib/` was
one closed box. In [boxyhq/saas-starter-kit](https://github.com/boxyhq/saas-starter-kit) you
now see inside it, with no click:

- `nextAuth.ts` `signs in`. From there the lines go through `email/sendMagicLink.ts` and
  `accountLock.ts` to `email/sendEmail.ts`, which `sends e-mails`.
- `stripe.ts` `takes payments`, `recaptcha.ts` asks `www.google.com`, and `prisma.ts` and
  `permissions.ts` ask the database. `+37 more` opens the complete folder.

The rows come from what the code does, never from the name of a file. The folder opens in a
Next.js app when one of these is in it:

- a way from the file that sets up a sign-in library to a file that calls a service. The
  libraries are Better Auth, NextAuth (Auth.js), Clerk, AuthKit of WorkOS, Auth0 and Lucia;
- two or more files that call a service.

Only one folder opens, with at most 8 rows. It stays one box when the picture would be too
small to read. **A sign-in that you wrote by hand, or with another library, is not found:** no
row says `signs in`. The files that call a service still have their rows.

**`ikarita open` is faster at the first time:**

- **The page does not wait.** The card of a part says when the comment that describes it last
  changed. ikarita asks git for each of these dates. Before, the page waited for all of them,
  and again after each commit. In a generated repository with 5 000 described files, the page
  opens after 2.0 s; it took 29.7 s.
- **The date comes after the rest of the card.** The card shows the description at once. The
  other dates are made while you look at the map.
- **After a commit, only some dates are asked again:** the ones of the files that the new
  commits changed. The others stay.
- **`Share` waits for all dates,** because a shared map has them. Directly after the first
  `ikarita open` of a very large repository this can take about as long as the page took
  before: 24 s in the same repository. The page says that it waits.
- `ikarita open --out` and `ikarita share` still wait for all dates the first time.

This is for comments in the code, in each language. A description that `ikarita describe`
wrote has its own date and never waited.

**Fixed:**

- **A broken file no longer removes your descriptions.** When you committed, for example, a
  `package.json` with a conflict mark of git, ikarita removed the texts that `ikarita describe`
  had written for its parts. After the repair, the parts came back with no text. Now the texts
  stay, and the terminal names the file to repair.
  - **To get a lost text back,** take the description file from the commit before the loss: the
    guide has the two commands, in
    [Keep it current](https://ikarita.dev/docs/keep-it-current).
  - **What still goes:** when you delete an ordinary code file, or leave it empty, its
    description goes too, as before.
- **Each line to a service has its word,** for example `sends e-mails`. At the edge of the
  picture the word could be missing. This is for each framework whose path of a request is on
  the map.
- **A service that only a library of the repository calls has its line,** for example the
  e-mail server behind `packages/mail`. Before, its box had no line.
- **When you select an open folder in `Impact`,** the parts inside it have their normal look.
  Before, they were dim, as if they had no relation with it.

### When you update from `0.1.0-alpha.37`

The committed map changes one time, and only its version:

- CI installs the version that the CI job file names. So CI stays on
  `0.1.0-alpha.37` until you commit the new map.
- With `0.1.0-alpha.38`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`, `AGENTS.md`
  and the CI job file together.
- Your descriptions stay as they are.
- Then each person of the team needs `0.1.0-alpha.38`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- A link that an older ikarita shared still opens, with the view of its
  own version. The map data keeps format 10 (`ikarita map --json`).

An update from `0.1.0-alpha.35` or older changes more, for example the pages of a
Rails app: see the
[README of 0.1.0-alpha.36](https://github.com/ikarita-dev/ikarita/blob/v0.1.0-alpha.36/README.md#status).

## `0.1.0-alpha.37` (2026-12-26)

New since `0.1.0-alpha.36`: the card of a table says more, in an app in Rust with Axum
whose code has SQL. Click the name of a table in `ikarita open` to see the card.

- **What the table is for comes first.** The words of its author are directly below the
  name. When there are none, the card says `The map found no comment about this table.`
  ikarita writes no purpose itself. Laravel and CakePHP have this too.
- **The tables that point to another one.** For example `Points to releases` and
  `builds_logs points to it`. A click on a name shows the card of that table.
- **The columns, with their types.** They are the ones of now, after each migration.
- **`Copy query`** copies a `SELECT` with these columns and `LIMIT 20`. Put it into your own
  database program. ikarita never connects to a database, asks for no password and shows no
  data.
- **The card says when it is not sure.** When the map cannot read a statement for sure, the
  card says that the list can be incomplete. In four apps with 197 tables, no list that the
  card gave as complete was different from PostgreSQL.
- **Your computer keeps this.** A shared map and the page of `--out` have no column and no
  such line.

Faster, for each language: `Different now`, the git hook and `ikarita check` do not copy
pictures, fonts, videos and other media any more. In a generated repository with 5 000 code
files and 300 MB of media, `Different now` takes 1.7 s; it took 2.4 s. The map is the same.

### When you update from `0.1.0-alpha.36`

The committed map changes one time, and only its version:

- CI installs the version that the CI job file names. So CI stays on
  `0.1.0-alpha.36` until you commit the new map.
- With `0.1.0-alpha.37`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`, `AGENTS.md`
  and the CI job file together.
- Your descriptions stay as they are.
- Then each person of the team needs `0.1.0-alpha.37`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- A link that an older ikarita shared still opens, with the view of its
  own version. The map data keeps format 10 (`ikarita map --json`).

An update from `0.1.0-alpha.35` or older changes more, for example the pages of a
Rails app: see the
[README of 0.1.0-alpha.36](https://github.com/ikarita-dev/ikarita/blob/v0.1.0-alpha.36/README.md#status).

## `0.1.0-alpha.36` (2026-12-26)

New since `0.1.0-alpha.35`: the map of a Ruby on Rails app says which addresses to check
after a change.

- **Addresses to check for Rails.** The card of a model, a view, a helper, a job, an e-mail
  or a script names the addresses that can use it. So does the card of a change, and the
  picture shows the way of a request to it.
  - The map follows the code from `config/routes.rb`: the controllers and their filters,
    the callbacks of the models, the views and their layouts.
  - A callback has only the addresses that cause it. For example, `after_create` has the
    addresses that create a record.
- **One closed row for `approximate`, for each framework.** An address is `approximate` when
  the code does not say for sure that it uses the file. The title and the boxes count only
  the other ones. Open the row to see the approximate ones.

Fixed:

- In `config/routes.rb`, the options of `with_options` count. Before, the map named
  addresses that the app does not have.
- In a Rails app, a file of `app/` with a name such as `test_mail_controller.rb` is on the
  map. Rails loads it, and the map took it for a test.
- In the card of a change, `no line here` could stand at a part that the addresses use,
  because the picture hides the line. The line shows now, in each framework. In the
  example app in Go, 9 of 23 files had this fault.
- When ikarita stops because of a defect, it says so and names the place. Before, it could
  stop with no message.

### When you update from `0.1.0-alpha.35`

The committed map changes one time:

- CI installs the version that the CI job file names. So CI stays on
  `0.1.0-alpha.35` until you commit the new map.
- With `0.1.0-alpha.36`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`, `AGENTS.md`
  and the CI job file together.
- **With a Rails app,** the first page and the pages of the files get the section
  "Addresses to check". A page comes for a file `test_<name>.rb` of `app/`. When the
  routes use `with_options`, wrong addresses go away and missing ones come.
- **With an app of another framework,** a line can change in "Addresses to check": the
  limit of 16 is now one for the sure addresses and one for the approximate ones, so a line
  that said `More than 16 routes` can name them.
- **With other code,** only the version changes.
- Your descriptions stay as they are.
- Then each person of the team needs `0.1.0-alpha.36`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- A link that an older ikarita shared still opens, with the view of its
  own version. A link that you share now has a snapshot of version 19. The map data keeps
  format 10 (`ikarita map --json`).

An update from `0.1.0-alpha.33` or older changes more, for example the pages of a
Next.js app and the format of the map data: see the
[README of 0.1.0-alpha.34](https://github.com/ikarita-dev/ikarita/blob/v0.1.0-alpha.34/README.md#status).

## `0.1.0-alpha.35` (2026-12-26)

New since `0.1.0-alpha.34`: the card of a change says what each address does now that it
did not do before.

- **Different now.** In `ikarita open`, choose a change in the view `Change`. The card
  has one line for each difference of an address, for example `+ It can now write loans.`
  - The sign `+` is new. The sign `−` is no longer there.
  - `Changed, same way` lists the addresses whose code changed, but that use the same
    tables, services and pages. A rule in this code can be different: the map does not
    see rules.
  - Click an address. Its picture has the same signs, and the change stays open.
  - The work that is not committed yet has it too. The card says from which time its
    code is.
- **Where a table is made.** Click the name of a table on the card of a change or of an
  address. You see the file and the line that make it, the comment of its author, and the
  addresses that write it and read it.
- **Your computer keeps this.** A shared map and the page of `--out` have no difference,
  no place of a table and no comment of its author.
- **`ikarita map` suggests the commit of the map.** It shows the git commands to copy.
  They commit only the map, and leave your other files as they are. When the code changed
  too, it says to commit the map with the code.

### When you update from `0.1.0-alpha.34`

The committed map changes one time, and only its version:

- CI installs the version that the CI job file names. So CI stays on
  `0.1.0-alpha.34` until you commit the new map.
- With `0.1.0-alpha.35`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`, `AGENTS.md`
  and the CI job file together.
- Your descriptions stay as they are.
- Then each person of the team needs `0.1.0-alpha.35`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- A link that an older ikarita shared still opens, with the view of its
  own version. The map data keeps format 10 (`ikarita map --json`).

An update from `0.1.0-alpha.33` or older changes more, for example the pages of a
Next.js app and the format of the map data: see the
[README of 0.1.0-alpha.34](https://github.com/ikarita-dev/ikarita/blob/v0.1.0-alpha.34/README.md#status).

## `0.1.0-alpha.34` (2026-12-26)

New since `0.1.0-alpha.33`: the first picture of a Next.js app follows a request.

- **The path of a request for Next.js.** The folder `app/` or `pages/` is one frame, and
  each row in it has its address, for example `/repairs/[id]`. The lines go from the
  request to the data: `proxy.ts` or `middleware.ts`, the pages, the folder that asks
  the database, the pieces of the pages and the outside services.
  - The line `requests` shows a call from the browser to an address or to a server
    action of the app.
  - The box of the pieces says how many of its files run in the browser.
  - The map names the tables of Prisma and Drizzle.
- **Addresses to check for Next.js.** The card of a file names the pages and the other
  addresses that use it, also through a layout, a server action or a call from the
  browser. When each address in a folder uses the file, the folder is one row.
- **Where and why, for Next.js too.** The card of a change has its addresses to check,
  and the picture shows the way of a request to it.
- **A new home page.** On [ikarita.dev](https://ikarita.dev) you can use the map of one
  bike workshop, in Next.js and in Rails.

Fixed:

- In a repository with a Rust app too, the card of a change that no Rust address uses
  does not say "can use" any more.

### When you update from `0.1.0-alpha.33`

The committed map changes one time:

- CI installs the version that the CI job file names. So CI stays on
  `0.1.0-alpha.33` until you commit the new map.
- With `0.1.0-alpha.34`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`, `AGENTS.md`
  and the CI job file together.
- **With a Next.js app,** the first page gets the sections "The path of a request" and
  "Addresses to check". The pages of the files name their addresses and new relations:
  the calls of an address, the server actions, the tables and the folders that
  `proxy.ts` runs before. No page comes and no page goes.
- **With other code,** only the version changes, and one line in "What the map
  did not look for" names Next.js too.
- Your descriptions stay as they are.
- Then each person of the team needs `0.1.0-alpha.34`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- **A shared link still opens,** with the view of its own version. You do not have to
  share again. A link that you share now has a snapshot of version 18.
- **When a program of yours reads `ikarita map --json`,** the map data has format 10 now,
  not 9. No key goes away. New values are the fact `runs-in` of a file (`browser` or
  `server`) and the facts `calls-route` and `calls-action` of a relation. A program that
  accepts only format 9 must accept 10.

An update from `0.1.0-alpha.32` or older changes more, for example the block of rules
in `AGENTS.md`: see the
[README of 0.1.0-alpha.33](https://github.com/ikarita-dev/ikarita/blob/v0.1.0-alpha.33/README.md#status).

## `0.1.0-alpha.33` (2026-12-26)

New since `0.1.0-alpha.32`: the view `Change` shows where and why the code changed.

- **Where and why, for each change.** In `ikarita open`, the view `Change` lists the
  commits since the compared point. Each one has the reason and the places that it
  changed. Work that is not committed yet is the first row.
  - Click a change. The picture marks only its places. The card has the reason, the
    addresses to check and the files.
  - For CakePHP, Laravel, Axum and Go, the picture also shows the way of a request
    to these places. A place that no way reaches says `no line here`.
- **The words come from the commit messages.** ikarita writes none of them. A commit
  with no reason says `The commit gives no reason.`
- **The messages never leave your computer.** A shared map and the page of `--out`
  have no message.
- **Your agent writes the reason.** The rules in `AGENTS.md` and the skill ask it to
  say, in each commit, what was wrong or missing for the user, and never to invent it.

Fixed:

- In "Addresses to check", the title and the row `+N more` could give two different
  numbers. Now both count addresses: GET and POST of one path are one address.

### When you update from `0.1.0-alpha.32`

The committed map changes one time, and only its version. The block of rules in
`AGENTS.md` changes one time too:

- **The block has a new rule 4.** It asks your agent for the reason in the body of
  each commit, in plain words, and to keep the style of your repository for the
  subject. When `CLAUDE.md` has the block, it changes there too. To keep the block
  as it is, set `IKARITA_NO_AGENTS=1`.
- CI installs the version that the CI job file names. So CI stays on
  `0.1.0-alpha.32` until you commit the new map.
- With `0.1.0-alpha.33`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`, `AGENTS.md`
  and the CI job file together.
- Your descriptions stay as they are.
- Then each person of the team needs `0.1.0-alpha.33`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- A link that an older ikarita shared still opens, with the view of its
  own version. The map data keeps format 9 (`ikarita map --json`).

An update from `0.1.0-alpha.31` or older changes more, and a link that
`0.1.0-alpha.18` to `0.1.0-alpha.26` made can name files that you never
committed: see the
[README of 0.1.0-alpha.32](https://github.com/ikarita-dev/ikarita/blob/v0.1.0-alpha.32/README.md#status).

## `0.1.0-alpha.32` (2026-12-26)

New since `0.1.0-alpha.31`: in a Rust app with Axum, you can follow one address.

- **Follow one address, for Rust with Axum.** Click the green mark on the box of
  the routes, then click an address or paste a URL. The picture shows only the way
  of this address, and the card says it in steps: the files that join the routers,
  the function that answers, the tables that it can read and write, the services
  and the page. CakePHP and Laravel have it since `0.1.0-alpha.29`.
  - The tables come from the text of SQL, for example with sqlx, also the tables
    that a query joins.
  - When the way is not complete, the card says it. An app with Diesel or SeaORM
    gets the name of the library and the words that tables can be missing.
- **Many tables in a list by folder,** for each language. When an address uses more
  than 6 tables, the card groups them, and the ones that it writes are first.
- **The way of an address on a large picture is easier to read.** Its boxes keep a
  size that you can read, and only the lines between them are strong.
- **The page shows its first picture sooner.** In five large repositories it takes
  7 % to 22 % less time.

Fixed:

- An app in the root folder, for example a Rails app, opened one level too high when
  a command line program beside it has a small local server. Now its picture is the
  first one when it answers more than half of the addresses.

### When you update from `0.1.0-alpha.31`

The committed map changes one time, and only its version:

- CI installs the version that the CI job file names. So CI stays on
  `0.1.0-alpha.31` until you commit the new map.
- With `0.1.0-alpha.32`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`, `AGENTS.md`
  and the CI job file together.
- Your descriptions stay as they are.
- Then each person of the team needs `0.1.0-alpha.32`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- A link that an older ikarita shared still opens, with the view of its
  own version. The map data keeps format 9 (`ikarita map --json`).

An update from `0.1.0-alpha.30` or older changes more, and a link that
`0.1.0-alpha.18` to `0.1.0-alpha.26` made can name files that you never
committed: see the
[README of 0.1.0-alpha.31](https://github.com/ikarita-dev/ikarita/blob/v0.1.0-alpha.31/README.md#status).

## `0.1.0-alpha.31` (2026-12-26)

New since `0.1.0-alpha.30`: a Rails app shows how a request moves through it, and
the map names the tables of your models.

- **The path of a request, for Ruby on Rails.** The first picture goes from the
  left to the right: `config/routes.rb`, the controllers, the views and the files
  for the browser. The models and the database are below them. The boxes have the
  names of your folders.
  - The box of the routes says how many URLs the app has. A click opens all
    routes, each with the page that it shows.
  - A line says what the app does with an outside service: `takes payments`,
    `sends e-mails`, `keeps files`, `signs in`. It starts at the code that calls
    the service. When only the settings name it, the line starts there.
- **The names of the tables, for Rails, CakePHP and Laravel.** The box of the models
  says `7 tables: repairs, bikes, customers +4`, the most used first. The box of
  the database says how many tables the app has.
- **What the app does with a service, for CakePHP and Laravel too.**
- **Each outside service, database and store of the app has its box** in the
  picture of a request. A service that no code calls has no line, and says why it is
  there: `package in Gemfile`.
- **The card of a database names the line that chooses it,** for example
  `config/database.yml:2`.
- **The page of `ikarita open` opens sooner.** For the repository of ikarita, the
  first picture shows after 0.2 seconds, not after 0.5.

Fixed:

- Two correct forms of new Ruby stopped the reader in the middle of a file:
  `tag.div id: 1, &` and `def index = render json: notes`. The map lost the code
  after them, also a call to a service.
- After a zoom to the complete picture, a change of the view could stop the page.
  All older versions have this fault.
- An app in the root folder with its own engine or library in the repository opened
  at the level of the repository. Now the path of its requests is the first picture.
- In the view Change, a changed Go package also named addresses of a file that did
  not change. The list of the addresses to check is shorter now.

### When you update from `0.1.0-alpha.30`

The committed map changes one time:

- CI installs the version that the CI job file names. So CI stays on
  `0.1.0-alpha.30` until you commit the new map.
- With `0.1.0-alpha.31`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`, `AGENTS.md`
  and the CI job file together.
- **In each map,** one line of "What the map did not look for" names Rails too.
- **With Rails,** the routes, the settings and the folders of the views get their
  own pages, and the pages of the controllers and of the models have more lines. A
  service that only `config/` names (OmniAuth, `config/storage.yml`) has a line
  from there.
- **With a database that a settings file chooses,** its page names the line.
- Your descriptions stay as they are. The text of an app can say "The code
  changed after this text" when this version finds a new box inside the app: read
  this text again. Two other kinds of text can say it with no change of the code: a
  text in a folder that git ignores, and a text that comes
  later from a branch of an older version. Write such a text again.
- Then each person of the team needs `0.1.0-alpha.31`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- A link that an older ikarita shared still opens, with the view of its
  own version. The map data keeps format 9 (`ikarita map --json`).

An update from `0.1.0-alpha.29` or older changes more, and a link that
`0.1.0-alpha.18` to `0.1.0-alpha.26` made can name files that you never
committed: see the
[README of 0.1.0-alpha.30](https://github.com/ikarita-dev/ikarita/blob/v0.1.0-alpha.30/README.md#status).

## `0.1.0-alpha.30` (2026-12-25)

New since `0.1.0-alpha.29`: a Rust app and a Go app show how a request moves
through them, and you find the way of an address from each card.

- **The path of a request, for Rust and Go.** The first picture of an Axum app, or
  of a Go app with net/http, chi, Gin, Echo or gorilla/mux, goes from the left to
  the right: the way in, the code that answers, and the code that asks the
  database. The boxes have the names of your folders.
  - A box says how many URLs its code answers, and which tables it can read and
    write. The tables come from the SQL in your code and from GORM.
  - The pages of Askama, `html/template` and templ show beside the code, and so
    does the static folder.
  - `can` means that the code of an address can reach the table. A request does
    not always do it.
- **Addresses to check, for Rust and Go too.** Choose a file in `Impact`, or look
  at a changed file in `Change`: the card names the addresses that can use it. The
  committed map has the same section, so an agent reads it before a change. Two or
  three short sentences say what the list can miss.
- **Find the way of an address from each card, for CakePHP and Laravel.** Each
  address on the card of an app or of a controller is a button now, and a field
  above the list finds a URL. The box of the routes has the green mark
  `155 URLs ›`: a click opens all routes.
- **The reason of a quiet box is never cut.** A folder with no part says in complete
  words why it has none.

### When you update from `0.1.0-alpha.29`

The committed map changes one time:

- CI installs the version that the CI job file names. So CI stays on
  `0.1.0-alpha.29` until you commit the new map.
- With `0.1.0-alpha.30`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`, `AGENTS.md`
  and the CI job file together.
- **In each map,** one line of "What the map did not look for" names more
  frameworks.
- **With Axum,** the pages of the code that a request reaches get the section
  "Addresses to check".
- **With Go,** they get this section too, and the routes get their complete address:
  `GET /admin/stock` and not `GET /stock`. The routes of Gin, Echo and gorilla/mux
  are new on the map. A folder that the code serves from a constant or a setting
  can get its box.
- **With Rust,** a static folder that the program holds gets its box.
- **With a library that sends e-mails by SMTP,** for example nodemailer, PHPMailer
  or lettre, the app gets the box `SMTP`.
- Your descriptions stay as they are. The text of an app can say "The code
  changed after this text" when this version finds a new box inside the app: read
  this text again. Two other kinds of text can say it with no change of the code: a
  text in a folder that git ignores, and a text that comes
  later from a branch of an older version. Write such a text again.
- Then each person of the team needs `0.1.0-alpha.30`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- A link that an older ikarita shared still opens, with the view of its
  own version. The map data keeps format 9 (`ikarita map --json`).

An update from `0.1.0-alpha.28` or older changes more, and a link that
`0.1.0-alpha.18` to `0.1.0-alpha.26` made can name files that you never
committed: see the
[README of 0.1.0-alpha.29](https://github.com/ikarita-dev/ikarita/blob/v0.1.0-alpha.29/README.md#status).

## `0.1.0-alpha.29` (2026-12-25)

New since `0.1.0-alpha.28`: follow one address of your app, and a picture of the
impact that you can read in a full folder.

- **Follow one address, for CakePHP and Laravel.** Choose the routes and click an
  address, or paste a URL. The picture then shows only the way of this address:
  the route, the code that answers, the tables that it can read and write, and
  the page that it shows. The card says the same in words, step by step, with
  the file and the line of each step.
  - In `ikarita open` in a terminal, a click on a step opens the file at its
    line.
  - `can` means that the code of this address can reach the table. A request does
    not always do it. The card says how many queries have a table that the map
    cannot name.
  - The card always lists what the map does not follow: the sign-in and the
    middleware, events and jobs, code that the app chooses only when it runs, and
    more.
  - `ikarita share` can send a link that opens at an address.
- **`Impact` is readable in a full folder.** In a picture with more than 40 lines,
  only the lines of the selected part show. Point at a marked box to see its way
  to the selected part. What may be affected is quieter than what uses the part
  directly.
- **An Axum app has the complete addresses.** The map joins the routers of
  different functions and files: `GET /admin/late` and not `GET /`, on the card
  of the code that answers. In the picture of a crate, the folder `src/` is a
  frame around its modules.
- **A Go app has its map with an old `go`, or with none.** Before, `ikarita map`
  stopped when the `go.mod` asked for a newer Go than the computer has. Now it
  reads the packages from the files, downloads nothing and prints a warning.

Fixed:

- In `0.1.0-alpha.27` and `0.1.0-alpha.28`, a mouse click on `+N more` in the
  picture of a CakePHP or a Laravel app opened nothing. Now it opens the folder.

**These frameworks have no address to follow yet:** Symfony, Rails, Django,
FastAPI, Flask, Next.js, Nuxt, SvelteKit, Astro, Express, and the libraries of Go
and Rust. Rust is next. For these, a click on an address selects the file of its
code, as before. The clearer `Impact` works for each language.

### When you update from `0.1.0-alpha.28`

The committed map changes one time:

- CI installs the version that the CI job file names. So CI stays on
  `0.1.0-alpha.28` until you commit the new map.
- With `0.1.0-alpha.29`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`, `AGENTS.md`
  and the CI job file together.
- **With no Rust code,** the line `calls through a trait` leaves the list "What the
  map did not look for": only Rust has such calls.
- **With CakePHP or Laravel,** the first page can name the queries whose table the
  code does not say, and a list "Addresses to check" can get an address more.
- **With Axum,** the routes get their complete address and their handler, and some
  routes are new.
- Your descriptions stay as they are, and none becomes old by the update
  itself. Two kinds of text can say "The code changed after this text" with no
  change of the code: a text in a folder that git ignores, and a text that comes
  later from a branch of an older version. Write such a text again.
- Then each person of the team needs `0.1.0-alpha.29`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- A link that an older ikarita shared still opens, with the view of its
  own version. The map data keeps format 9 (`ikarita map --json`).

An update from `0.1.0-alpha.27` or older changes more, and a link that
`0.1.0-alpha.18` to `0.1.0-alpha.26` made can name files that you never
committed: see the
[README of 0.1.0-alpha.28](https://github.com/ikarita-dev/ikarita/blob/v0.1.0-alpha.28/README.md#status).

## `0.1.0-alpha.28` (2026-12-25)

New since `0.1.0-alpha.27`: read a file in the map, and see which addresses to
check when you change one.

- **Read a file in the map.** Run `ikarita open` in a terminal and click a file
  of the list. A Markdown file shows as a formatted document, each other text
  file with line numbers. A file that is a part of the map shows its card first,
  with the button `Read the file`. This works for each language.
  - A shared map and the page of `ikarita open --out` never hold the text of a
    file.
  - A file that usually holds a secret, for example `.env` or `*.pem`, does not
    show. ikarita knows it by its name, so it cannot find a password inside
    another file.
  - Images do not show yet.
- **Addresses to check, for CakePHP and Laravel.** Choose a file in `Impact`, or
  look at a changed file in `Change`: the card names the addresses of your app
  that use it. An address that the code does not prove says `approximate`. A
  sentence says what the list can miss, for example an association of another
  table, an event or a queue. The committed map has the same section, so an
  agent reads it before a change.
- **`Change` hides no change.** A changed folder or file is never hidden behind
  `+N more` with no word, and a mark never cuts a name.

**Other frameworks do not have the addresses yet.** Rust is next. An app of
Symfony, Rails, Django, FastAPI, Next.js or another framework has the list, the
boxes of its top folders and the text of its files.

### When you update from `0.1.0-alpha.27`

The committed map changes one time:

- CI installs the version that the CI job file names. So CI stays on
  `0.1.0-alpha.27` until you commit the new map.
- With `0.1.0-alpha.28`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`, `AGENTS.md`
  and the CI job file together.
- **With CakePHP or Laravel,** the pages of the templates and of the code that
  the routes reach get the section "Addresses to check", and the first page says
  what it is. With CakePHP, new lines can come: from the code to a setting that
  it reads, and to the layout that the framework uses with no name in the code.
- **With other code,** nothing else changes but the version.
- Your descriptions stay as they are, and none becomes old by the update
  itself. Two kinds of text can say "The code changed after this text" with no
  change of the code: a text in a folder that git ignores, and a text that comes
  later from a branch of an older version. Write such a text again.
- Then each person of the team needs `0.1.0-alpha.28`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- A link that an older ikarita shared still opens, with the view of its
  own version. The map data keeps format 9 (`ikarita map --json`).

An update from `0.1.0-alpha.26` or older changes more, and a link that
`0.1.0-alpha.18` to `0.1.0-alpha.26` made can name files that you never
committed: see the
[README of 0.1.0-alpha.27](https://github.com/ikarita-dev/ikarita/blob/v0.1.0-alpha.27/README.md#status).

## `0.1.0-alpha.27` (2026-12-24)

New since `0.1.0-alpha.26`: the map looks like your repository, and the first
picture of a CakePHP or a Laravel app follows a request.

- **The list "Parts" is the file list of your repository,** as GitHub shows
  it: the hidden files too, folders first. A folder in grey has no part on the
  map, and the words after its name say why, for example `test code`. This works
  for each language.
- **Each folder at the top of an app has a box in the picture,** for each
  language. A small quiet box says why the folder has no part, or how much is
  in it. Click it to see its files.
- **The path of a request, for CakePHP and Laravel.** The first picture shows
  the routes, the controllers, the models, the templates, the files for the
  browser and the database, each in the frame of its folder, with words on the
  lines: `runs`, `asks`, `shows`, `reads and writes`. Click the routes and paste
  a URL: the card shows the code that answers and the page that it shows. The
  settings are on the map too, with the database that a file chooses, never with
  a value.
- **Python code is read faster:** 5 to 30 % less time in the public projects
  that we measured, for example 2.09 s in place of 2.87 s, with the same map.
- **An app with templates keeps its map after the commit of the map.** The
  pages in `docs/ikarita/` are never read as code.

An app of another framework, for example Symfony, Rails, Django, FastAPI or
Next.js, gets the list and the boxes of its top folders, but not the path of a
request. The first page of the map says it.

### Fixed: a shared map could name files that you never committed

From `0.1.0-alpha.18` to `0.1.0-alpha.26`, a shared map could hold the names of
new files that are in no commit, when they were in a **content folder** or a
**static folder** of the map, for example `content/` or `public/`. The box
counted them, and the change view named them. This is true for `ikarita share`,
for the button `Share` and for `ikarita open --out`. The content of these files
was never in the map, and files that git ignores were not named. The share
service cannot read a map, so only a person with the complete link, or with the
file, could see the names.

Now a shared map is made without the files that are in no commit. Two kinds
stay: new code that has its own box, and a new manifest such as `package.json`.

What you can do for an older share:

- **A link of the command:** `ikarita share --list` shows the links of this
  computer that still work. `ikarita unshare <id>` deletes one now.
- **A link of the button `Share`:** click `Delete link` in its message. When the
  message is closed, the link stops on its date, after 30 days.
- **A file of `ikarita open --out`:** delete it where you put it.

Then share again with this version. Each link stops by itself, after at most 90
days.

### When you update from `0.1.0-alpha.26`

The committed map changes one time:

- CI installs the version that the CI job file names. So CI stays on
  `0.1.0-alpha.26` until you commit the new map.
- With `0.1.0-alpha.27`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`, `AGENTS.md`
  and the CI job file together.
- **In each repository,** the first page gets one more line in "What the map did
  not look for": the path of a request in another framework.
- **With CakePHP or Laravel,** the map gets a page for the routes, for the
  settings and for each folder of templates, and the pages around them change.
  The first page gets the section "The path of a request". A class that only
  names an error of a database library has no line to the database any more.
- **With another PHP program,** the first page can name an app whose routes no
  pattern of ikarita knows.
- **With other code,** nothing else changes but the version. The list and the
  quiet boxes are only on the page of `ikarita open`.
- Your descriptions stay as they are, and none becomes old by the update
  itself. `ikarita map` and the hook write a new code hash into the description
  of a part whose files moved into a new part, and one line says how many. Two
  kinds of text can say "The code changed after this text" with no change of
  the code: a text in a folder that git ignores, and a text that comes later
  from a branch of an older version. Write such a text again.
- Then each person of the team needs `0.1.0-alpha.27`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- A link that an older ikarita shared still opens, with the view of its
  own version. The map data has format 9 (`ikarita map --json`): the new keys
  are there only when a part has them.

An update from `0.1.0-alpha.25` or older changes more, for example in a
repository with Go or Rust code that reads a folder: see the
[README of 0.1.0-alpha.26](https://github.com/ikarita-dev/ikarita/blob/v0.1.0-alpha.26/README.md#status).

## `0.1.0-alpha.26` (2026-12-24)

New since `0.1.0-alpha.25`: the map shows the folders that Go and Rust code
reads and serves, and all the routes of more CakePHP apps.

- **Content folders of Go and Rust.** A folder of files that the code reads
  or embeds (texts, data, translations) is one box, with a dashed line from
  the code that reads it: `os.ReadFile("content/faq.md")`, `//go:embed`,
  `std::fs`, `include_str!` or `include_dir!`.
- **Static folders of Go and Rust.** The folder that a program serves is a box
  inside it, and its card says the address (`served at`). In Go this works
  for net/http (also with chi and gorilla/mux), Gin, Echo and Fiber. In
  Rust it works for tower-http (Axum), Actix, Rocket, Warp, rust-embed and
  include_dir.
- **The assets folder of a Cloudflare Worker**, from its Wrangler file, is a
  box too.
- **CakePHP routes with `:controller` and `:action`.** An app that writes its
  routes in this form had almost no route on its map. The map now gives each
  action its route, reads the route files that `config/routes.php` includes,
  and follows the order in which CakePHP tries the routes.
- **What no address reaches in CakePHP.** The first page of the map names each
  controller that no route reaches, and each action that `DashedRoute` makes
  unreachable, for example `add_agency`.

We compared the map with public projects. Of the folders of Go and Rust, 37
boxes are right, none is wrong, and 2 are missing: their code is inside
`lazy_static!`. In Tatoeba, a CakePHP app, all 190 public actions have their
route (177 before).

**What the map does not find in these folders and routes:**

- a static folder of another library, for example Beego in Go, or Poem,
  Salvo and Tide in Rust;
- a path that the code makes when it runs, or that fits two places of the
  repository: the first page of the map names the call;
- a CakePHP action that comes from a base class or a trait, and the routes
  that a function of the project adds.

"Known limits" has the complete list.

**When you update from `0.1.0-alpha.25`,** the committed map changes one
time:

- CI installs the version that the CI job file names. So CI stays on
  `0.1.0-alpha.25` until you commit the new map.
- With `0.1.0-alpha.26`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`, `AGENTS.md`
  and the CI job file together.
- **In each repository,** the first page loses or changes a line in "What the
  map did not look for", because ikarita now reads the folders of Go and
  Rust.
- **With Go or Rust code, or a Wrangler file,** the map gets a page for each
  new folder, and the pages of the parts around it change.
- **With CakePHP,** the routes change on the pages of the controllers. A route
  that another one always answers first goes from the map.
- **With other code,** nothing else changes but the version.
- Your descriptions stay as they are, and none becomes old by the update
  itself. When this version finds more in a part, for example a folder that
  it serves, `ikarita map` and the hook write a new code hash into its
  description, and one line says how many. Two kinds of text can say "The code
  changed after this text" with no change of the code: a text in a folder
  that git ignores, and a text that comes later from a branch of an older
  version. Write such a text again.
- When a folder of code becomes a static folder, it needs no description:
  `ikarita describe --prune` removes its old text.
- Then each person of the team needs `0.1.0-alpha.26`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- A link that an older ikarita shared still opens, with the view of its
  own version. The map data keeps format 8 (`ikarita map --json`).

An update from `0.1.0-alpha.24` or older changes more, for example in a
repository with Python, or with a website beside its API: see the
[README of 0.1.0-alpha.25](https://github.com/ikarita-dev/ikarita/blob/v0.1.0-alpha.25/README.md#status).

## `0.1.0-alpha.25` (2026-12-24)

New since `0.1.0-alpha.24`: the map shows what a Python app does with no
user, what it reaches outside, and which code answers a website beside it.
This is the last of three releases for Python: Django, FastAPI, Flask,
packages, scripts and notebooks are complete as planned.

- **Schedules.** Each schedule of Celery beat, APScheduler and Airflow with a
  fixed time is a job box. A line goes to the code that it runs, and the card
  shows the time as the code writes it.
- **Services by address.** A request to a fixed address, for example
  `httpx.get("https://api.acme.dev")`, gives a line to the service of its
  host.
- **Content and models.** A folder of files that the Python code reads (data,
  prompts, a trained model) is one box, and its card lists the routes that
  show it (`shown at`).
- **Notebooks.** Each Jupyter notebook is a box with its title and its
  imports. ikarita never reads an output, because it can hold private data.
- **From a website to the app beside it, for each language.** When a website
  and its API are two apps of one repository, a call such as
  `fetch("/api/v1/items")` gives a dashed line to the file that answers. When
  two apps can answer, there is no line, and the map says it.
- **The install with Rust** shows `cargo install` first, which each person
  with Rust has. `cargo binstall` needs an extra tool.

We compared the map with public projects: in khoj, the 44 lines from
the website to the API are all right, and 11 calls with `useSWR` have no line
yet. All 44 notebooks of fastbook have their title.

**What the map does not find in Python:**

- a schedule whose time comes from a name or the environment, or that a
  database holds;
- the routes that a package or a function adds, for example Flask-RESTful or
  `include("allauth.urls")`: the map shows the address or names the place;
- the commands of `argparse`, and the resources and prompts of an MCP server;
- a function that a signal, a plugin or a name in another string gives.

"Known limits" has the complete list.

**When you update from `0.1.0-alpha.24`,** the committed map changes one
time:

- CI installs the version that the CI job file names. So CI stays on
  `0.1.0-alpha.24` until you commit the new map.
- With `0.1.0-alpha.25`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`, `AGENTS.md`
  and the CI job file together.
- **With Python code,** the map gets a page for each schedule, each new
  service, each content folder and each notebook. The pages of the parts
  around them change, and so does "What the map did not look for" on the
  first page.
- **With a website and its API in one repository,** also with no Python, the
  new dashed lines come into the pages of both.
- **With other code,** only the version changes.
- Your descriptions stay as they are.
- Then each person of the team needs `0.1.0-alpha.25`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- A link that an older ikarita shared still opens, with the view of its
  own version. The map data keeps format 8 (`ikarita map --json`).

An update from `0.1.0-alpha.22` or older changes more, because
`0.1.0-alpha.23` was the first version that reads Python: see the
[README of 0.1.0-alpha.23](https://github.com/ikarita-dev/ikarita/blob/v0.1.0-alpha.23/README.md#status).

## `0.1.0-alpha.24` (2026-12-24)

New since `0.1.0-alpha.23`: the map shows what a user, a terminal or an AI
assistant can reach in a Python app. This is the second of three small
releases for Python.

- **Routes.** The card of a file lists the routes that it answers in Django,
  Django REST framework, FastAPI and Flask, for example
  `GET /api/v1/items/{id}`, each at the line of its function. ikarita follows
  the prefix of each router, blueprint and `include`.
- **Templates and pages.** The card also lists the templates that a view
  shows, and the pages of a Streamlit app.
- **Commands.** The card shows each command as a person types it, for example
  `manage.py close_orders` or `parcel send`: the commands of the manifest,
  Django, Click, Typer and Flask.
- **Tools of an MCP server.** The card lists each tool with the name that the
  assistant sees, for example `tool jira_find`.
- **No wrong address.** A part of a path that the code gives only when it
  runs shows as `…`. `ANY` says that the code names no method.
- **For each language:** a badge on a box shows whole or not at all. The card
  has each of them.

We compared the map with the code of three public projects: it finds all 855
routes of open-webui, all 179 routes of healthchecks and all 98 tools of
mcp-atlassian.

**What the map does not find yet in Python:**

- the schedules, the services that the code reaches by an address, the
  content folders and the notebooks: the next release;
- the routes that a package or a function adds, for example Flask-RESTful or
  `include("allauth.urls")`: the map shows the address or names the place;
- the commands of `argparse`, and the resources and prompts of an MCP server;
- a function that a signal, a plugin or a name in another string gives.

"Known limits" has the complete list.

**When you update from `0.1.0-alpha.23`,** the committed map changes one
time:

- CI installs the version that the CI job file names. So CI stays on
  `0.1.0-alpha.23` until you commit the new map.
- With `0.1.0-alpha.24`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`, `AGENTS.md`
  and the CI job file together.
- **With no Python code,** only the version changes.
- **With Python code,** no page comes or goes. The routes, the templates, the
  commands and the tools come into the pages of their files, of the folders
  around them and of the app. "What the map did not look for" on the first
  page changes too.
- Your descriptions stay as they are.
- Then each person of the team needs `0.1.0-alpha.24`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- A link that an older ikarita shared still opens, with the view of its
  own version. The map data keeps format 8 (`ikarita map --json`).

An update from `0.1.0-alpha.22` or older changes more, because
`0.1.0-alpha.23` was the first version that reads Python: see the
[README of 0.1.0-alpha.23](https://github.com/ikarita-dev/ikarita/blob/v0.1.0-alpha.23/README.md#status).

## `0.1.0-alpha.23` (2026-12-24)

New since `0.1.0-alpha.22`: ikarita reads Python, and your coding agent can
install ikarita for you.

**Python.** This is the first of three small releases for Python.

- **Python apps.** Each Django project, FastAPI or Flask app, Streamlit app,
  MCP server, package and folder of scripts is one box. ikarita runs no
  Python code and needs no Python.
- **The words of your framework.** Open the app to see its folders and
  files, for example `Django models`, `FastAPI router` or `Flask
  blueprint`.
- **What uses what.** Each import gives an exact line to the file that
  defines the name, also when an `__init__.py` repeats it. So you see what
  can break when you change a model.
- **What each part does.** The docstring of a file is its description.
  `ikarita describe` writes a missing one, with no change to the code.
- **Services and data.** The packages give the outside services, also the AI
  services and the vector databases, for example Anthropic or Qdrant. The
  settings give the database engine; when only a default names it, the card
  says so. ikarita never opens `.env`.
- **Static folders.** The folders that Django, Flask or FastAPI serves are
  boxes inside the app.

**What the map does not find yet in Python:**

- the routes, the templates, the commands and the tools of an MCP server:
  the next release;
- the schedules, the services that the code reaches by an address, the
  content folders and the notebooks: the release after it;
- a function that a signal, a plugin or a name in another string gives.

"Known limits" has the complete list.

**The install by your agent.** Paste one line into your coding agent:
`Read https://ikarita.dev/setup.md and follow it.` The agent shows you a list
and stops. It installs after your yes, and opens the map. The commands by
hand are the same as before. The install script now names the right file for
the `PATH` line with bash on macOS: `~/.bash_profile`, not `~/.bashrc`.

**When you update from `0.1.0-alpha.22`,** the committed map changes one
time:

- CI installs the version that the CI job file names. So CI stays on
  `0.1.0-alpha.22` until you commit the new map.
- With `0.1.0-alpha.23`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`, `AGENTS.md`
  and the CI job file together.
- **With no Python code,** only the version changes.
- **With Python code,** the map gets a page for each app, folder and file of
  Python, and for each new service and database. Before, the first page only
  said `Python: 28 files` under "Languages that the map cannot read". JavaScript
  with a `package.json` in the folder of a Python app can move into the box
  of that app, with its pages.
- **With only Python code,** `ikarita map` stopped with an error before. Now
  it makes the map.
- Your descriptions stay, also when their part moves into another box.
- Then each person of the team needs `0.1.0-alpha.23`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- A link that an older ikarita shared still opens, with the view of its
  own version. The map data keeps format 8 (`ikarita map --json`).

## `0.1.0-alpha.22` (2026-12-24)

New since `0.1.0-alpha.21`: the map shows what a PHP app does with no user,
and what it reaches outside. This is the last of three releases for PHP:
Laravel, Symfony, CakePHP and plain PHP are complete as planned.

- **Schedules.** Each schedule that a Laravel or a Symfony app declares, for
  example `Schedule::command('orders:close')->daily()` or `#[AsCronTask]`,
  is a job box. A line goes to the code that it runs, and the card shows
  the time as the code writes it.
- **Services by address.** A request to a fixed address, for example with
  `Http::get`, Guzzle or curl, gives a line to the service of its host.
- **Content folders.** A folder of files that the PHP code reads is one box,
  and its card lists the routes that show the content (`shown at`).
- **From the browser to the controller.** A `fetch('/api/orders')` in the
  JavaScript of a PHP app gives a dashed line to the controller of that
  route.

For each language:

- A Rails route with a part of its path that is not a fixed text now shows,
  with `…` for that part, as in PHP.
- A folder with a template that a part shows is no content folder.
- The button that makes a card large covers no text of the card.

**What the map does not find in PHP:**

- the routes that a package adds, for example `Auth::routes()`, Filament or
  API Platform, and the routes of another framework, for example Slim;
- a schedule whose time or command the code makes when it runs. CakePHP
  declares no schedule in its code;
- the content of a Blade, Twig or CakePHP template;
- the class that a service container, a facade or a hook gives. A WordPress
  site gets boxes for its files, but no line for its hooks. This is not
  planned.

"Known limits" has the complete list.

**When you update from `0.1.0-alpha.21`,** the committed map changes one
time:

- CI installs the version that the CI job file names. So CI stays on
  `0.1.0-alpha.21` until you commit the new map.
- With `0.1.0-alpha.22`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`, `AGENTS.md`
  and the CI job file together.
- **With PHP code,** the map gets a page for each schedule, each new service
  and each content folder. The pages of the parts around them change, and
  so does "What the map did not look for" on the first page.
- **With a Rails app,** a route with a part that is not fixed comes into the
  page of its controller.
- **With other code,** most repositories change only their version. When a
  content folder holds a template that a part shows, its page goes.
- Then each person of the team needs `0.1.0-alpha.22`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- A link that an older ikarita shared still opens, with the view of its
  own version. The map data keeps format 8 (`ikarita map --json`).

An update from `0.1.0-alpha.19` or older changes more, because
`0.1.0-alpha.20` was the first version that reads PHP: see the
[README of 0.1.0-alpha.20](https://github.com/ikarita-dev/ikarita/blob/v0.1.0-alpha.20/README.md#status).

## `0.1.0-alpha.21` (2026-12-24)

New since `0.1.0-alpha.20`: the map shows what a user of a PHP app can
reach. This is the second of three small releases for PHP.

- **Routes.** The card of a controller of Laravel, Symfony or CakePHP lists
  its routes, for example `GET /orders/{order}`, each at the line of the
  method that answers. A route with its code in the route file is on the
  card of the app.
- **Views.** The card also lists the views that the file shows, for example
  `orders/show.blade.php` or a page of Inertia.
- **Commands.** The card of an Artisan, Symfony or CakePHP command shows its
  name, for example `orders:close`.
- **No wrong address.** A part of a path that the code gives only when it
  runs shows as `…`, for example `GET /…/map`.

We compared the map with the API routes that three public projects publish
(BookStack, wallabag and Passbolt): the map finds all 154.

**What the map does not find yet in PHP:**

- the schedules, the services that the code reaches by an address, and the
  content folders: the next release;
- the routes that a package adds, for example `Auth::routes()`, Filament or
  API Platform, and the routes of another framework, for example Slim;
- the content of a Blade, Twig or CakePHP template;
- the class that a service container, a facade or a hook gives. So a
  WordPress site gets boxes for its files, but no line for its hooks.

"Known limits" has the complete list.

**When you update from `0.1.0-alpha.20`,** the committed map changes one
time:

- CI installs the version that the CI job file names. So CI stays on
  `0.1.0-alpha.20` until you commit the new map.
- With `0.1.0-alpha.21`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`, `AGENTS.md`
  and the CI job file together.
- **With no PHP code,** only the version changes.
- **With PHP code,** no page comes or goes. The routes, the views and the
  commands come into the pages of their files, of the folders around them
  and of the app. The first page has new lines in "What the map did not
  look for".
- Your descriptions stay as they are.
- Then each person of the team needs `0.1.0-alpha.21`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- A link that an older ikarita shared still opens, with the view of its
  own version. The map data keeps format 8 (`ikarita map --json`).

An update from `0.1.0-alpha.19` or older changes more, because
`0.1.0-alpha.20` was the first version that reads PHP: see the
[README of 0.1.0-alpha.20](https://github.com/ikarita-dev/ikarita/blob/v0.1.0-alpha.20/README.md#status).

## `0.1.0-alpha.20` (2026-12-24)

New since `0.1.0-alpha.19`: ikarita reads PHP. This is the first of three
small releases for PHP.

- **PHP apps.** Each Laravel, Symfony or CakePHP app, each Composer package
  and each plain PHP website is one box. ikarita runs no PHP code and needs
  no PHP and no Composer.
- **The words of your framework.** Open the app to see its folders and
  files, for example `Eloquent models`, `Symfony controllers` or `CakePHP
  tables`.
- **What uses what.** A class name gives an exact line to the file of the
  class. So you see what can break when you change a model. The names that
  CakePHP finds by its convention give a dashed line.
- **What each part does.** The `/** … */` block of a class is its
  description. `ikarita describe` writes a missing one, with no change to
  the code.
- **Services and the database.** The Composer packages give the outside
  services, for example Stripe. The configuration gives the database
  engine. When only a default names the engine, the card says so. ikarita
  never opens `.env`.
- **One box with the JavaScript.** The JavaScript that a PHP app builds, and
  its static folder, are inside the box of the app. This is also new for a
  Rails app that builds with Vite.

**What the map does not find yet in PHP:**

- the routes, the views and the commands: the next release;
- the schedules, the services that the code reaches by an address, and the
  content folders: the release after it;
- the class that a service container, a facade or a hook gives. So a
  WordPress site gets boxes for its files, but no line for its hooks.

"Known limits" has the complete list.

**When you update from `0.1.0-alpha.19`,** the committed map changes one
time:

- CI installs the version that the CI job file names. So CI stays on
  `0.1.0-alpha.19` until you commit the new map.
- With `0.1.0-alpha.20`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`, `AGENTS.md`
  and the CI job file together.
- **With no PHP code and no Rails app that builds with Vite,** most
  repositories change only their version. The page of a database whose
  engine a file sets now says `engine set in <file>`.
- **With PHP code,** the map gets a page for each app, folder and file of
  PHP. Before, the first page only said `PHP: 23 files` under "Languages
  that the map cannot read". The JavaScript of the app had a box of its own;
  its pages move into the box of the app.
- **In a Rails app that builds with Vite,** the pages of the JavaScript also
  move into the box of the app.
- The descriptions of the moved files stay. A description of the old
  JavaScript box itself has no part any more: ikarita names it, and
  `ikarita describe --prune` removes it.
- Then each person of the team needs `0.1.0-alpha.20`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- A link that an older ikarita shared still opens, with the view of its
  own version. The map data has format 8 now (`ikarita map --json`).

## `0.1.0-alpha.19` (2026-12-24)

New since `0.1.0-alpha.18`: the descriptions are outside the code. You can
use ikarita with no comment in a code file.

- **Description files.** Each description goes into
  `docs/ikarita/descriptions/`, one file for each app. The entry keeps who
  wrote the text, when, and for which commit. When the code changes after
  the text, the card says so in one quiet line.
- **`ikarita describe`.** An agent or a person writes a description with
  one command. `ikarita describe --import` copies the doc comments that you
  have into the description files; it changes no code file.
- **Edit in the map.** Run `ikarita open` in a terminal and select a part.
  Its card has `Edit` or `Add a description`, then `Save`, then `Commit`.
- **Nothing to choose.** The description templates and the command
  `ikarita template` are gone. A doc comment that exists still counts.
- **A missing description is a warning.** `ikarita check` does not fail on
  it. `required = true` in `ikarita.toml` makes it an error.
- **Texts only for you.** When git ignores the folder of the descriptions,
  the texts stay on your computer, and nothing asks for one.
- **No name in a shared map.** A map that you share says "a person" in place
  of the name of the person who wrote a text.
- **A faster page in Safari.** The first page of `ikarita open` comes at
  once. Before, it could take 10 seconds.
- **A clearer prompt for your agent.** It names the commands that show the
  map and change no file:
  [Use it with your agent](https://ikarita.dev/guide/use-it-with-your-agent).

How it works is in "Descriptions are part of the work".

**When you update from `0.1.0-alpha.18`,** the committed map changes one
time:

- CI installs the version that the CI job file names. So CI stays on
  `0.1.0-alpha.18`, with its rules, until you commit the new map.
- With `0.1.0-alpha.19`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`, `AGENTS.md`
  and the CI job file together. The first page, the page of each part with
  no description and the pages that name such a part change.
- **When your `ikarita.toml` has `template` or `custom`,** the two keys do
  nothing now. `map` and `check` print one note until you remove them. The
  comments that your agents wrote stay, and the map still shows them.
- **When your CI failed on a missing description,** it now only warns. To
  keep the failure, write this in `ikarita.toml`:

  ```toml
  [descriptions]
  required = true
  ```

  The variable `IKARITA_DESCRIPTIONS` (`warn` or `fail`) still works and
  wins over the file.
- `ikarita map` writes the new rules for agents into `AGENTS.md`: use
  `ikarita describe`, and add no description comment to a code file.
- Then each person of the team needs `0.1.0-alpha.19`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- A link that an older ikarita shared still opens, with the view of its
  own version. The map data has format 7 now (`ikarita map --json`).

## `0.1.0-alpha.18` (2026-12-23)

New since `0.1.0-alpha.17`: the map shows more of the app than its code.

- **Content folders.** A folder of files that the code reads, for example
  the lessons in `content/`, is one box on the first picture. A dashed
  line goes to it from each part that reads it. The box counts the files,
  for example `92 .mdx, 15 .md`.
- **`shown at`.** The card of a content folder lists the pages and the
  routes that show the content, for example `/learn/[slug]`. The list is
  approximate.
- **Static folders.** The folder of files that a website serves as they
  are, for example `public/` with fonts and pictures, is one box inside
  its app.
- **The changed files of a folder.** In the change view, a folder is
  changed when a file in it changed, and its card lists the changed
  files. The parts that read the folder may be affected.
- **No description needed.** The facts of a folder take the place of a
  description, so no command asks for one.

The folders are for TypeScript, JavaScript and Ruby. The static folder is
`public/` of Next.js, Astro, Nuxt, React Router, Vite, Vue, Svelte and
Rails, and `static/` of SvelteKit. The content and static folders of Go,
Rust and PHP, and the source folder of a Wrangler file, are not covered
yet.

**When you update from `0.1.0-alpha.17`,** the committed map changes one
time, more than at the last updates:

- With `0.1.0-alpha.18`, `ikarita check` fails until you run
  `ikarita map`, or commit, one time. Commit `docs/ikarita/`,
  `AGENTS.md` and the CI job file together.
- A new page comes for each content folder and each static folder. The
  pages of the parts around them change. The first page has new lines in
  "What the map did not look for". A repository with no such folder
  changes only in its first page.
- The CI job of a repository installs the version that its file names. So
  CI stays on `0.1.0-alpha.17` and stays green until you commit the new
  map, and that commit moves the CI job too.
- Then each person of the team needs `0.1.0-alpha.18`: an older ikarita
  never writes over the map of a newer one, and its `ikarita check` says
  which version to install.
- A link that an older ikarita shared still opens, with the view of its
  own version. The map data has format 6 now (`ikarita map --json`).

## `0.1.0-alpha.17` (2026-12-23)

New since `0.1.0-alpha.16`, from nothing to a map with no Rust toolchain:

- **An install script.** `curl -fsSL https://ikarita.dev/install.sh | sh`
  downloads the binary of the release for your system, checks its
  SHA-256, and puts it in `~/.local/bin`. A wrong checksum stops it, and
  it installs nothing. Then it installs the skill for your coding agents.
  It needs no `sudo`, and it changes no shell profile.
- **`cargo binstall`.** With cargo-binstall, cargo downloads the same
  binary, with no build. On Linux it is the static binary, also on a
  system with glibc.
- **A page for agents.** `https://ikarita.dev/llms.txt` tells a coding
  agent in plain text what ikarita is, how to install it, and which
  command to run.
- **A prompt for your agent.** The home page and the guide page
  [Use it with your agent](https://ikarita.dev/guide/use-it-with-your-agent)
  have a text to copy. With it, your agent installs ikarita, opens the
  map of each repository that you name, and gives you a link.
- **The skill can show you the map.** Its new section "Show the map to
  the person" tells an agent to run `ikarita open`, or
  `ikarita share --days 7 --json` when you want a link. An agent does not
  run `ikarita map` only to show the map, because `map` changes the
  repository.

The script and `cargo binstall` install a binary on macOS and Linux, on
arm64 and x86-64. Windows is not supported yet, and there is no Homebrew
formula yet.

The map data keeps format 5. The first `ikarita map` after the update
changes only the version: in the committed map, in the block of
`AGENTS.md` and in the CI job file. Commit them.

## `0.1.0-alpha.16` (2026-12-21)

New since `0.1.0-alpha.15`:

- **`ikarita open` says when the committed map is old.** When an older
  ikarita made the map files in `docs/ikarita/`, `open` prints the note
  `map-older`, the same note as `ikarita check`. The legend of the page
  has one more line that names the version of the map files, and the
  button `Legend` has a small dot. `open` does not write the map: run
  `ikarita map` or commit to update it. A shared page never shows the
  line or the dot.
- **A grid of dots on the map.** Each page of a map (the page of `open`,
  a page of `open --out`, a shared page and the live map of the site)
  has a grid of dots behind the picture. The dots move with the picture,
  so you see where you are when you move or zoom. The frame of a group
  is a soft panel with round corners, and the dots show through it.
- **A new look for the site.** `https://ikarita.dev` has a white ground
  and a flat look. The terminal windows stay dark. The live map of the
  home page keeps its dark ground.

The map data keeps format 5. The first `ikarita map` after the update
changes only the version: in the committed map, in the block of
`AGENTS.md` and in the CI job file. Commit them.

## `0.1.0-alpha.15` (2026-12-20)

New since `0.1.0-alpha.14`, for Rails (the last of three releases for
Ruby):

- **Jobs from declared schedules.** Each task of `config/recurring.yml`
  (Solid Queue), each key of a schedule of sidekiq-cron or
  sidekiq-scheduler, and each time of the `every` blocks of whenever
  (`config/schedule.rb`) is a job box. Its card shows its schedule as
  written, its environments, its class or its command, and its file.
  The schedule has no `(UTC)`: it runs in the time zone of the app. A
  line goes from the job to the file of its class. A job whose class is
  not on the map, a schedule in code (for example `good_job` or an
  `every` with a variable), and a schedule file that the map cannot read
  are named on the first page of the map.
- **Services by an address in Ruby code.** A call of `Net::HTTP`,
  `URI.open`, Faraday or HTTParty to a fixed address gives a line to the
  service of its host, also when no gem names the service. The address
  can be in a constant, a local variable, the default of a parameter or
  `ENV.fetch("NAME", "https://…")`. The map never reads the value of a
  variable.
- **The import map of a Rails app.** The JavaScript reader reads
  `config/importmap.rb`. A `pin` or a `pin_all_from` to a file in
  `app/javascript/` makes the import of that name an exact line between
  the browser files, for example from `application.js` to each Stimulus
  controller. A pinned package that the catalog knows goes to its
  service, with the version of its comment.
- **The browser code calls its own Rails app.** A `fetch("/orders")` in
  the browser code of a Rails app gives a dashed line to the controller
  file of that route. When two controllers have the same path, the
  method of the call (`POST`, `axios.post`) chooses the route.

The first `ikarita map` after the update changes the committed map of a
Rails app, on purpose: it gets the job boxes, the lines of its import
map and of its calls, and the services that its Ruby code reaches by an
address. The map data keeps format 5. Commit the new map.

## `0.1.0-alpha.14` (2026-12-20)

New since `0.1.0-alpha.13`, for Rails (the second of three releases for
Ruby):

- **The routes are entry points.** The reader reads `config/routes.rb`
  of each Rails app and engine, and each file that `draw` names, as
  data. Each route is an entry point `REST` of its controller file, for
  example `GET /orders/:id` on `app/controllers/orders_controller.rb`,
  at the line of `def show`. It reads `get`, `post`, `patch`, `put`,
  `delete`, `match`, `root`, `resources` and `resource` (with `only:`
  and `except:`), nested resources, `member`, `collection`, `shallow`,
  `namespace`, `scope`, `controller`, `concern` and `concerns:`. Both
  branches of an `if` count. The `mount` of an engine of the repository
  is the entry point `ANY /reports/*` of the engine. A route of the
  host app finds its controller also in an engine of the repository.
- **Routes that a gem adds are listed as not read.** A method of a gem,
  for example `devise_for :users`, gives no route. The first page of the
  map names it at its line, under "What the map did not look for". So
  does a route whose controller is not on the map, and a route whose path
  is not a fixed text.
- **The views are pages of their controller.** Each view in
  `app/views/orders/`, for example `orders/show.html.erb`, is a page of
  `orders_controller.rb`. A view of `app/views/order_mailer/` is a page
  of the mailer. A partial and a layout are no page. The card of a
  controller lists its routes and its views in "Entry points and pages",
  and the card of the Rails app lists those of all its parts.
- **The associations are dashed lines.** `belongs_to`, `has_one`,
  `has_many` and `has_and_belongs_to_many` give a dashed line to the
  model of the name, also with `class_name:` and `through:`. The line
  says its call, for example `has_many :line_items`. `polymorphic: true`
  gives no line.
- **The inflection rules of Rails.** The reader holds the English rules
  of Rails, so `resource :profile` finds `ProfilesController` and
  `has_many :people` finds `Person`. It also reads the
  `irregular`, `uncountable` and `acronym` calls and the simple `plural`
  and `singular` rules of `config/initializers/inflections.rb`. The first
  page of the map names a rule that it cannot read.
- **A long box label breaks at a natural point.** A label breaks only
  after `_`, `-`, `/` or a space, or before the extension, for example
  `playlists_` / `controller.rb`. A line that does not fit ends with
  `…`. This is true for each language.

The first `ikarita map` after the update changes the committed map of a
Rails app, on purpose: its controller files get their routes and views,
and its models get the lines of their associations. The map data keeps
format 5. Commit the new map.

**Next, not released yet: the jobs and the addresses of Ruby.** The next
release reads the jobs of `config/recurring.yml`, sidekiq-cron and
whenever, the services that Ruby code reaches by an address, and the
import map of a Rails app.

## `0.1.0-alpha.13` (2026-12-19)

New since `0.1.0-alpha.12`, for Ruby (the first of three releases for
Ruby):

- **Ruby code is on the map.** A new reader reads the Ruby code of the
  repository. It needs no `ruby` and no `bundle`, and it runs no code. A
  gem (a `.gemspec`), a Rails app or engine, a Sinatra, Hanami or Rack
  app (`config.ru`) and a Ruby program (a `Gemfile`) are apps with their
  own box. Open one to see its folders and its `.rb` files. The
  description of a file is the block of `#` lines directly above its
  class or module. A gem uses the `summary` of its gemspec.
- **A Rails app is one box.** All that is in the folder of a Rails app
  or engine is inside its box, also its browser code in `app/javascript`
  and a `package.json` that only builds that code. A program whose
  `package.json` is in the folder of the Rails app, for example a
  Node.js program, is a part inside the Rails app. A website in its own
  subfolder, outside the folders of Rails, stays its own box.
- **The folders of Rails have their own words.** For example,
  `app/models` is `Rails models`, `app/controllers` is
  `Rails controllers`, and `app/javascript` is `browser code`. The same
  is true for views, helpers, jobs, mailers, channels, components and
  concerns.
- **The lines between Ruby files.** `require` and `require_relative`
  give exact lines. A constant name, for example `Order` in a
  controller, gives a dashed line to the file that owns it by the naming
  rule of Zeitwerk, here `app/models/order.rb`. These lines are
  approximate: the map does not follow the ancestors of a class or
  `constantize`, and its first page says so. A base class of the app,
  for example `ApplicationRecord` or `ApplicationController`, gets no
  line; the card of the file names it.
- **Gems are services and databases.** The catalog has 52 gems, for
  example `stripe`, `aws-sdk-s3`, `twilio-ruby`, `sentry-ruby`, `pg` and
  `redis`. `sidekiq` goes to Redis. The OmniAuth gems for Google, X and
  Facebook go to three new sign-in services. Active Record goes to the
  database of each `adapter:` of `config/database.yml`, so each model
  reaches, for example, PostgreSQL.
- **Variables.** `ENV["X"]`, `ENV.fetch("X")` and `ENV.key?("X")` give
  the names of the variables, never their values. A read in a file of
  `config/` counts for the whole app. The map never reads the encrypted
  credentials.
- **A line from a local address to a program.** A string
  `http://127.0.0.1:<port>` or `http://localhost:<port>` in Ruby code
  gives a dashed line to the one program of the repository whose start
  script listens on that port.
- **The box of a service shows one package,** with no version, for
  example `package stripe in Gemfile`. The card shows each package.

The first `ikarita map` after the update changes the committed map of a
repository with Ruby code, on purpose: Ruby leaves "Languages that the
map cannot read", and each Ruby app gets its pages and lines. The map
data is now format 5 (the new relation `constant`). Commit the new map.

**Next, not released yet: more of Rails.** The next release reads the
routes of `config/routes.rb`, the views as pages of their controller,
and the associations of the models. A later release reads the jobs of
`config/recurring.yml` and of other schedules, the addresses of the HTTP
calls of Ruby, and the import map of a Rails app.

## `0.1.0-alpha.12` (2026-12-19)

New since `0.1.0-alpha.11`, for Vue, Svelte and Astro:

- **Component files are on the map.** The reader now reads the script
  blocks of each `.vue`, `.svelte` and `.astro` file: `<script>` and
  `<script setup>` of Vue, the scripts of Svelte, and the `---` block
  and the scripts of Astro. Each file is a part with the word
  `Vue component`, `Svelte component` or `Astro component`, and has its
  own page. Each line number is the line in the file.
- **The imports of component files are exact lines.** An import from a
  component file gives a line, and so does an import of one, for
  example `import Cart from "./Cart.vue"`. An import with no extension,
  such as `./Cart`, also finds `Cart.vue` or `Cart/index.vue`, as Vue CLI
  and Nuxt 2 do.
- **The aliases of frameworks.** When the `paths` of `tsconfig.json`
  give no match, these names now find their file: `~/`, `@/`, `~~/` and
  `@@/` of Nuxt, `$lib` of SvelteKit, and `@/` of Vue CLI (`src/`) and of
  the Laravel Vite plugin (`resources/js/`). `#imports` of Nuxt and
  `$app` of SvelteKit are modules of the framework: they give no line
  and no entry.
- **The description of a component file** is the comment at the top of
  its first script block (Astro: the `---` block). A `.vue` or
  `.svelte` file with no script can have an HTML comment `<!-- … -->` on
  line 1. A comment directly above a declaration, for example above
  `interface Props`, describes that declaration and not the file: put an
  empty line after it, or the tag `@file`. The template view shows the
  template inside the first script block, and the lines of the hook and
  of CI say where to write it.
- **The words `Vue app` and `Svelte app`.** A Vue CLI app or a Laravel
  app with Vue was a `Node.js program`. It is now a `Vue app`: a website
  with the static folder `public/`. A Vite app keeps `Vite website`.
- **The pages of Nuxt.** Each file in the `pages/` folder of a Nuxt app
  is a page, with its route as the code writes it, for example
  `/users/_id` (Nuxt 2) or `/users/[id]` (Nuxt 3). The pages of
  SvelteKit and Astro are now on the page of their file.
- **Two new entries in "What the map did not look for".** A component
  that a template uses with no import line has no line to it. For a
  Nuxt app, or an app with `unplugin-vue-components` or
  `unplugin-auto-import`, the map also names the components and
  functions that the framework imports with no import line.

The first `ikarita map` after the update changes the committed map of a
repository with `.vue`, `.svelte` or `.astro` files, on purpose: each
component file gets a page and its import lines, Vue, Svelte and Astro
leave "Languages that the map cannot read", and the pages of SvelteKit
and Astro move to the page of their file. Commit the new map.

## `0.1.0-alpha.11` (2026-12-19)

New since `0.1.0-alpha.10`, for Rust code:

- **A binding name in a Rust constant gives the line to its database.**
  `const DB_BINDING: &str = "DB";` with `env.d1(DB_BINDING)` now gives
  the line to the D1 database that the Wrangler file binds to `DB`, as
  `env.d1("DB")` does. A `static`, a `use` of the constant and a
  constant of another crate of the repository also count. A re-export
  does not count; the first page of the map names such a binding name.
- **A Wrangler file belongs to the Worker that its `main` names.** For
  example, a root `wrangler.jsonc` with
  `main = "crates/app-worker/build/index.js"` gives its databases to the
  crate `app-worker`. A library of another Worker no longer gets a line
  to them. A Wrangler file with no `main` uses the folder rule as
  before.
- **The routes of `worker::Router`.** Each route in one chain from
  `Router::new` or `Router::with_data` is now an entry point, for
  example `GET /api/items`. It is on the card of the module of its
  handler, so the line from a website that calls the route reaches that
  module. The first page of the map names the routes that are not in
  one chain.
- **The programs of a crate with a library.** `src/main.rs` and each
  file in `src/bin/` is now a part `binary-<name>` inside the crate,
  with its page `binary-<name>.md`. So `main.rs` gets its lines to the
  modules of the library of the same crate.

## `0.1.0-alpha.10` (2026-12-19)

New since `0.1.0-alpha.9`:

- **Description templates.** You now choose how agents write the
  description at the top of a file. Run `ikarita template` in a
  terminal: each template shows at the top of a real file of your code,
  and Save writes `ikarita.toml` at the root. Commit it. An agent or a
  script runs `ikarita template doc`, `ikarita template plain` or
  `ikarita template custom --text '<text>'`. A Rust part keeps `//!` and
  a Go package keeps `// Package <name>`. See "Descriptions are part of
  the work".
- **Before a template, nothing fails.** `ikarita map`, the hook and
  `ikarita check` only count the parts with no description and name
  `ikarita template`. The block of `AGENTS.md` and the skill tell agents
  to add no description comments. After a template, each line names the
  file, agents write the description in the template, and CI fails on a
  changed part with no description.
- In a terminal, `ikarita open` and `ikarita template` serve the page
  from a small server on `127.0.0.1` and wait. Stop it with Ctrl+C. The
  page can then save your template and show the top of a file. With
  `--json`, or with no terminal, `open` writes one file as before, so an
  agent never waits.
- In TypeScript and JavaScript, the first comment right after the
  imports can now be the description of the file. This is so when the
  file has no comment before its code, and an empty line or nothing
  comes after the comment, or the comment has a tag of a file such as
  `@file`. A section divider, for example `// ── Clients ──`, is never
  the description.
- The last line of `ikarita map` names `.github/workflows/ikarita.yml`
  also when only its version line changed.

## `0.1.0-alpha.9` (2026-12-18)

New since `0.1.0-alpha.8`:

- **ikarita now writes into `AGENTS.md`.** Each `ikarita map` and each
  commit write a short block of rules for agents into `AGENTS.md` at the
  root, between `<!-- ikarita:start … -->` and `<!-- ikarita:end -->`.
  It makes `AGENTS.md` when there is none, and never changes a line
  outside the block. It also writes the block into `CLAUDE.md`, only when
  that file exists and does not import `AGENTS.md`. To stop it, run
  `ikarita map --no-agents` or set `IKARITA_NO_AGENTS=1`. See
  "Descriptions are part of the work".
- Each commit prints one line for each part that it changes and that has
  no description, with the comment form of its language. The commit
  passes.
- **CI now fails on a changed part with no description.** `ikarita check`
  with a base commit fails when the change touches a part that has no
  description. A part that the change does not touch never counts, so old
  parts with no description never fail. To make it a warning, set
  `IKARITA_DESCRIPTIONS` to `warn` as a variable of the GitHub repository,
  or run `ikarita check --descriptions warn`.
- The CI job file gives the base commit to `ikarita check`. At the
  upgrade, a CI job file that you did not change gets the new text. A
  file that you changed keeps its text and gets only the new line
  `IKARITA_VERSION`: with no base, the rule of the descriptions does not
  run, and `ikarita check` says why. To get the rule, add the base by
  hand (see "The first map sets up the repository").
- The skill for agents tells an agent to write the description of each
  part that it changes, and how to repair the failure in CI.
- The legend of the map ends with the line `Version: ikarita <version>`.
- Each page of the map holds only the code that it can run, so the pages
  are smaller.

## `0.1.0-alpha.8` (2026-12-18)

New since `0.1.0-alpha.7`:

- Addresses. An address in the code, for example
  `"https://api.stripe.com/v1/charges"` in Rust, Go, TypeScript or
  JavaScript, gives a line to its service when a reviewed list of hosts
  names it. A package and an address of one service give one box. Another
  host gives a `web address` box, for example `nasa.gov`, only when the
  same file sends a request to it, so a link in a page gives no box. The
  map reads the host, never the path, the query or a value.
- Pages and routes. For Next.js, Astro and SvelteKit, the card of a
  website lists its pages and its route handlers by their route path,
  for example `POST /api/orders`. When a file of a website calls a path
  of its own site, for example `fetch('/api/orders')`, a dashed line goes
  to the part that serves it. A cron of `vercel.json` now has a line to
  its route file.
- `Used for`. The card and the page of an outside service, a web address
  and a database start with the parts of your code that use it, with the
  description of each part and how it reaches the service. So you see
  what each service is for, in your own words.
- The card of a service shows only the variables whose name has the
  prefix of the service, for example `STRIPE_`. The card of a web address
  shows its hosts and no variable.
- The first `ikarita map` also installs the skill for agents, when
  `~/.claude` or `~/.agents` is there, and a later `map` updates an older
  skill of ikarita. The skill tells an agent how to write a missing
  description in each language that ikarita reads.

## `0.1.0-alpha.7` (2026-12-18)

New since `0.1.0-alpha.6`:

- Outside services and databases. ikarita has a reviewed catalog of 58
  services and database engines, and of the packages that name them on
  npm, crates.io and Go modules. When your code depends on such a
  package, for example `stripe` or `pg`, the map shows a box such as
  `payment service Stripe` or `PostgreSQL database`, with a line from
  each part that uses it. This works for each host and each vendor. A
  package that is not in the catalog never makes a service. The card
  shows the packages and the names of the environment variables that the
  code reads, never their values. To add a package, change the two text
  files in `crates/model/catalog/`.
- Jobs. A declared schedule is a box above the code that it runs: a cron
  of a Wrangler file, a consumer of a queue of a Wrangler file, and a
  cron of `vercel.json`. A job of a Wrangler file has a line to its
  handler.
- The card of a service, a database and a job has the section
  `Not known from the code`: what the code cannot prove, for example
  whether a key is set in production, or what the app does when the
  service fails.
- When you change the view, the boxes move to their new places in 0.2 s,
  so the eye can follow them. With reduced motion, they jump.
- The committed map changes on purpose: it gets the pages of the
  services, the databases and the jobs, and the section
  `Not known from the code` on each page of a data store.
- The release stops before it publishes a crate when one of its crates is
  new on crates.io, so a release is never published in part.

These sources are not read yet. "Known limits" gives the full list.

- A service that the code calls only by a web address, for example with
  `fetch`, is not on the map yet. It comes in the next version.
- Jobs come only from Wrangler files and `vercel.json`. A job of another
  scheduler (for example a cron of a server, a timer in code, or a
  scheduler package) is not on the map. A cron of `vercel.json` has no
  line to its route file yet.

What ikarita does not find yet is in "Known limits".

## `0.1.0-alpha.6` (2026-12-17)

New since `0.1.0-alpha.5`:

- The folder map. A folder of the repository that holds two or more apps
  is one box on the first picture, for example `crates/` with
  `11 inside ›`. A click opens the folder as its own picture. So the
  first picture of a large repository is small: on ikarita it has 5
  boxes, not 15.
- Each picture has the boxes of its path at the top, then a frame whose
  head names the picture and counts its parts, for example
  `crates/ · 11 inside`. The rows of a picture fit a window of 3 to 2,
  and a small picture grows up to 150 %.
- An outside box shows its whole name, and a box never shows one word
  twice.
- The card shows the name of the part first, and its kind under it.
- The committed map in `docs/ikarita/` does not change. A link that you
  shared with an older version still opens, with the view of that
  version.
- The release stops before it publishes a crate when one of its crates is
  new on crates.io, so a release is never published in part.

What ikarita does not find yet is in "Known limits".

## `0.1.0-alpha.5` (2026-12-17)

New since `0.1.0-alpha.4`:

- ikarita reads TypeScript and JavaScript. The map shows each app, its
  folders and code files, and the imports between them. It needs no
  Node.js, and it never runs your code.
- When a Cloudflare Worker serves a website, a line goes from the Worker
  to the website.
- The map names each language that it cannot read, with its number of
  files. The card of an app says how many tests, scripts and helpers are
  not on the map.
- The path in the bar shows where you are: `shop › crate shop-api`. The
  title of the first picture gives the name of the repository and its
  number of parts. `N inside ›` is easier to see. A click on a part that
  holds only one folder goes through that folder.
- The map data has format 2: each part has a role and a word of its
  language. **The next `ikarita map` changes almost every page of
  a committed map. Commit it one time.** A link that you shared before
  still opens.
- The program is larger, 12 MB, because it holds the parsers of the two
  languages.

What ikarita does not find yet is in "Known limits".

## `0.1.0-alpha.4` (2026-12-17)

New since `0.1.0-alpha.3`:

- In the page of `ikarita open`, one click on `Share` gives a link. The
  page locks the map in the browser, sends only the locked map to the
  share service, and copies the link. The key never leaves your computer.
  The message can delete the link. `open --service <address>` chooses the
  share service.
- When the git hooks of a repository do not run ikarita (for example with
  `core.hooksPath`), `map` and `check` print one short line in place of
  four warnings. The new command `ikarita hooks` adds the hooks to a
  shared folder such as `~/.githooks`, or prints the lines to add.
- The legend shows only the marks of the view. The button `Legend` is
  always easy to see. What the map did not look for is on the card of
  its part and in the guide.
- The impact view says its message in one sentence above the map: how
  many parts may break if you change the selected part, and how many
  parts it needs.
- After a selection moved the picture, a click on a view fits the picture
  again.

## `0.1.0-alpha.3` (2026-12-16)

New since `0.1.0-alpha.2`:

- In the interactive page, the tree follows the folders of the
  repository.
- The button `Share position` takes the place of `Copy position`. In a
  shared map it copies the complete link. In a local page it copies the
  position, and its tip gives the `ikarita share` command that makes the
  link.
- The structure view and the impact view fit the window with no empty
  band, and the picture fits again when the view or the size of the
  window changes, until you move it.
- A map in a frame of a different page takes the wheel only after a click
  in it, so the page around it scrolls.
- The site [ikarita.dev](https://ikarita.dev/) has a live map and a guide.

## `0.1.0-alpha.2` (2026-12-16)

The first published version. See its
[README](https://github.com/ikarita-dev/ikarita/blob/v0.1.0-alpha.2/README.md).
