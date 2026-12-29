---
type: Spec
title: "ikarita spec 33k — the path of a request in a FastAPI app"
description: "The first step for Python: the picture of 33c for a FastAPI app with its tables from SQL text; what the reader must follow, each with a line of a public app; what stays a gap and how the card says it; the plan judged on nine public apps; and what the code for Rust gives again."
tags: [ikarita, spec, reader, python, page]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-30T03:27:58+09:00" }
---

The owner said yes to initiative I48 on 2026-12-29. This file is the plan of step 1. The lead accepted it
on the same day, with one repair: the way in. The build is on `feat/python-request`; the section "What is built" says how far it is. The picture is the one of
[33c](/spec/33c-request-map-rust.md), and the facts are the ones of
[33d](/spec/33d-request-map-rust-work.md).

| Step | What a person sees after it |
| --- | --- |
| **1** (this file) | the path of a request in a FastAPI app, and the tables that its SQL text names |
| 2 | the tables of SQLAlchemy and SQLModel |
| 3 | the same for Django, with the tables of its models |
| 4 | Flask |

Each step is its own small release (D1139). Five of the nine apps below have SQLAlchemy or SQLModel, and
one has Django models. This gives the order.

# The problem

The map of a FastAPI app has its addresses, but no path. For `huggingface/msgboard` (339a5b6) the
first picture has four equal boxes: `loadtests`, `space`, `hfspace` and `src/msgboard`. A person does
not see where a request comes in. The box `SQLite` names no table, and the app has 37.

# The picture

The two rules of 33a stay: no box leaves its folder, and no name is made. For msgboard:

- The frame is `src/msgboard/`, the chain of folders down to the first folder with more than one item.
- **Two ways in,** one below the other, each with its own line `request`: `server.py` with 91 URLs, and
  `space/` with 12 URLs. `space/` also says `runs server.py too`. No address is counted two times: 91
  and 12 are 103.
- **The files that are asked for data:** `store.py` (30 tables), `transfer.py` (12), `tasks.py` (11)
  and `summaries.py` (7).
- **The helpers:** `auth.py`, `db.py`, `blobs.py`, `presence.py` and the others. No request reaches a
  table in their own code. So `auth.py` is a small box, also when its name says more: the check of a
  token is `store.authenticate`.
- **Below:** SQLite with `36 of 37 tables`, and Hugging Face. A request reaches 36. Only the start and the
  loop of the server read the last one, `principal_presence`.
- **Each other top folder** is a quiet box with its reason. `space/` at the top is another program
  with 4 URLs of its own, so its box says `4 URLs`.

## The ways in

msgboard has four programs that start its app. `msgboard serve` (`cli.py:228`) and `local.py:17` start
the result of `create_app` of `server.py`. `space/app.py`, for a Hugging Face Space, starts the same
app and adds the addresses of `space/accounts.py`. `space/space_app.py`, at the top, starts it and adds
four addresses. A picture with one way in, `space/`, is false for a person who starts the app as the
README says. The rules (D1140):

1. **An address belongs to the file that puts it in the app.** For an address in the file that makes the
   app (`FastAPI()`), and for each router that this file includes, it is this file. When the app goes into a function of
   another file (`install(app, board)`), it is the file with this call.
2. **A way in is a file of rule 1 whose app a program of the repository starts.** A start is
   `uvicorn.run` or `uvicorn.Config`, also with the text `"web.main:app"`; the same for hypercorn; and
   a command `uvicorn`, `gunicorn`, `hypercorn` or `fastapi run` in a Dockerfile, a Compose file, a
   `Procfile` or a script. The object can be a class of the repository that makes the app in one of its
   functions, as `Dispatcher` of `space/app.py:80`.
3. **With more than one way in, the picture shows each one.** The one with the most URLs is first. When
   one starts the app of the other one, it says `runs server.py too`. No line `runs` goes from the first one
   to the second one.
4. **When no program is found,** each app that no other app holds (`mount`) is a way in. The list "What
   the map did not look for" then has the entry `the program that starts a FastAPI app: no file of the
   repository names it`, with the place of the app. An app that only a test starts is no way in.

# What the reader must follow

Each form has a real line. `msgboard` is the app above; the other apps are in the table below.

| Form | A real line | What the reader does |
| --- | --- | --- |
| routes inside a function | `server.py:462`, `@app.get("/v1/health")` in `create_app()` | the function that holds the route is a scope: `app`, `db` and `authn` are names of `create_app` |
| an app that comes in as a parameter | `space/accounts.py:170`, `def install(app: FastAPI, board: Board)` | the type of the parameter says that it is an app; each call of `install` gives the router that has the routes |
| `APIRouter` and `include_router` | full-stack-fastapi-template, `backend/app/api/main.py:7` | the prefixes join: the one of the router, the one of `include_router`, and the ones above |
| `Depends` in a parameter | backlogia, `web/routes/api_games.py:16`, `conn = Depends(get_db)` | the request passes `get_db` |
| `Depends` in a type | full-stack-fastapi-template, `backend/app/api/deps.py:26`, `SessionDep = Annotated[Session, Depends(get_db)]` | the same, through the name of the type |
| **a function given as a value** | `server.py:512`, `db.write(store.mark_all_read, p, time.time())` | the request passes `Database.write` and also `store.mark_all_read` |
| a method of a class in a variable | `server.py:430`, `db = board.db`, with `board: Board` | the type of the parameter, then the type of the attribute that `__init__` sets |
| a `lambda` in a call | `server.py:468`, `db.read(lambda c: c.execute("SELECT 1"))` | its body belongs to the function around it |
| SQL in a string | `store.py:93` | the names after `FROM`, `JOIN`, `INTO`, `UPDATE` and `DELETE FROM` |
| SQL that starts with a constant | `store.py:2600`, `MESSAGE_SELECT + " WHERE m.id = ?"` | the text of the constant, then the rest |
| the name of a table from a list in the code | `store.py:4735`, `for table in ("message_reactions", ...)` with `f"DELETE FROM {table} ..."` | each text of the list; only when each item is a text |
| a text with a condition | `store.py:3123`, `"... FROM principals" + (" WHERE ..." if active_only else "")` | the two texts |
| `CREATE TABLE` in a string | `db.py:11` | the names, in the order of the file |

## A function given as a value

This is how msgboard reaches its store, so the plan stands on it. The rule (D1141):

- A function of the repository that is an argument of a call **in a followed function** is a step.
- A function that is only in a list is no step. `server.py:163` has a set of 13 functions of the
  store that are safe to repeat. `Database.write` looks in this set. Without this rule, each write
  would reach each of the 13. The example has such a set as a trap.
- The card says `can`, as for the other languages. The function that gets the value can keep it and
  not call it.

## The tables

The rules are the ones of 33d, and the code is the same. The order of the statements is important:
`principals_v2`, `principals_v7`, `principals_v8` and `messages_v27` of msgboard are steps of a
migration. `db.py:123` gives the first one its last name, `principals`. The five `queue_...` tables
become `task_...`, and `grants` and `provisioner_policies` go away. The map must show none of them.

**A name counts only when a `CREATE TABLE` of the repository makes it.** In backlogia, a request reads
`GamePieces`, a table in the database of another program. The code does not make it, so the map does
not give it as a table of the app. A name after `WITH` is no table.

# What stays a gap, and the words

A gap is said on the card of the address and in "What the map did not look for". The words of step 1:

| The gap | A real line | The words |
| --- | --- | --- |
| the tables of SQLAlchemy and SQLModel | full-stack-fastapi-template, `class User(UserBase, table=True)` | `The map does not read the tables of SQLAlchemy and SQLModel yet.` |
| the tables of the Django models of a FastAPI app | khoj | `The map does not read the tables of Django models yet.` |
| queries in `.sql` files that `aiosql` gives | fastapi-realworld-example-app, `app/db/queries/queries.py:5` | `The map does not read the queries of aiosql.` |
| a repository class that `Depends` makes from an argument | fastapi-realworld-example-app, `Depends(get_repository(UsersRepository))` | `A dependency of this address is made when the app runs: tables can be missing.` |
| a table name that only the running code knows | open-webui, `internal/db.py:158` | `The map cannot name the table of 1 query.` (the words of 35a) |
| **a query whose text the code does not say** | `conn.execute(text)` with a text from another place | the same words of 35a (D1144) |
| routers in a list of objects | MoviePilot, `app/api/apiv1.py:11`, `spec.router` | the address starts with `/…`, as in D1019 |
| a program at another address | python-microservice-fastapi, `movie-service` asks `cast-service` | the line that the map has today; no path from one app into the other one |

An app with a gap for all of its tables gets the path, and no number of tables. **It never says
`0 tables`.** The line at the bottom is then `23 URLs in 5 files · the tables of SQLModel are not read
yet`.

**A router in a list of objects comes in at the app only when the App has one FastAPI app.** With two in one
App, the code does not say which one gets it. The address then stays at its own file, and "What the map did
not look for" has the place.

# The plan on nine public apps

A study program in Python has the rules above and reads the text only. It is not a part of the
product. The two rules for a name from a list and for a text with a condition are not in it, so its
open queries are too many by these.

| App | Its form | Addresses | They reach a table | Tables that step 1 names | Tables that step 1 cannot name |
| --- | --- | --- | --- | --- | --- |
| msgboard | one function, SQLite, SQL text | 135 | 118 | 37 of 37 | 0 |
| backlogia | routers, `Depends`, SQL text | 60 | 53 | 7 of 7 | 0 |
| full-stack-fastapi-template | routers, SQLModel | 23 | 0 | 0 | 2 |
| QuantGPT | routers, SQLAlchemy | 60 | 0 | 0 | 10 |
| open-webui | routers, SQLAlchemy | 843 | 40 | 1 | 62 |
| fastapi-realworld-example-app | routers, `aiosql`, Alembic | 19 | 0 | 0 | 7 |
| python-microservice-fastapi | two services, `Table(...)` | 7 | 0 | 0 | 2 |
| khoj | FastAPI with Django models | 106 | 1 | 1 | not counted |
| MoviePilot | routers in a list, SQLAlchemy | 564 | 0 | 0 | not counted |

What the numbers say:

- **The addresses are good in each form.** For msgboard, 134 decorators in the code give 135
  addresses, because one has `GET` and `HEAD`. For backlogia and the template, a count by hand gives
  the same number. MoviePilot has its addresses, but not their start.
- **The tables are complete for an app with SQL text, and missing for an app with an ORM.** Five of
  the nine apps have an ORM. So step 1 gives these apps the path, and step 2 gives them their
  tables. In the study, 22 of the 23 addresses of the template, 45 of the 60 of QuantGPT and 832 of
  the 843 of open-webui already reach a class of a table: the way is there, only the name is missing.
- **No false table came** in the ten addresses of msgboard that were read by hand. The table of
  open-webui (`document_chunk`) is true only for a person who chooses Oracle or MariaDB for the
  search: this is what `can` means.
- 17 addresses of msgboard reach no table. By hand, each one is right: pages, fonts, the state of the
  server, and the first steps of the sign-in, which live in the memory of the process.

# What the other languages give again

| Part | Again |
| --- | --- |
| the names, the use, the order of `CREATE`, `DROP` and `RENAME`, the columns, the keys (`crates/model/src/sql`, 1 765 lines) | all |
| the way of one address, the card, the checks, "Different now", the pull request comment, the picture and its layout (core and view) | all, they name no language |
| the routes with their prefixes | today's Python reader finds the routes; the joined prefixes need a check on each form above |
| the outline of a file, the scopes, the types, the calls | new, for Python only |

For the size: the part of a reader for a request has 5 365 lines for Rust, 5 164 for Go and 2 436 for
Next.js, without tests. Python has no traits, but it has scopes inside functions and few written
types. My estimate is between the one of Next.js and the one of Go.

# The order of work

0. The picture with more than one way in, in the core, for each language.
1. The outline of a Python file in the parse child, with a budget as in 33d.
2. The scopes and the types, then the steps, with `Depends` and a function given as a value.
3. The tables, with the shared SQL code, and the gaps with their words.
4. An example `python-request-board` with the answers written by hand before the program runs. It
   has each line of the table of forms, and each gap.
5. The nine apps again with the real program, then the times of `map` and `open` before and after.
6. The last test is msgboard at 339a5b6: 135 addresses, 36 of 37 tables and no false table. The lead reads ten
   addresses by hand: done on 2026-12-30, and the one gap that it showed is repaired (see the proof with SQLite).

# The decisions

| Decision | What it says |
| --- | --- |
| D1139 | The four steps and their order |
| D1140 | The ways in |
| D1141 | A function given as a value is a step only as an argument of a call in a followed function |

The virtual table `messages_fts` of msgboard is a search index of SQLite. It counts as a table, by the
rule for Rust and Go: a person who opens the database sees it. The number 37 has it.

## A query with an unknown text (D1144)

`conn.execute(x)` is a query also when the map cannot read `x`. Without a word, a person believes that the
address uses no other table. The rules:

- The object must be a database: its name says it (`conn`, `cursor`, `db`, `session`), and the code imports a
  library that sends queries. `tool.execute(x)` is no query.
- When `x` is a parameter of the function, each caller on the way says the text. The place is then the line of the
  caller that gives an unknown text. The same holds for `count = lambda sql: conn.execute(sql)`.
- A query that SQLAlchemy or SQLModel builds counts on the card too. The first page of the map has no line for each of
  them: it names the library one time. open-webui has 713 such queries.

# The proof with SQLite

A map can miss a table that no person thinks of. So the study asked SQLite itself, on 2026-12-30. The tests of
an app ran in a copy, with `set_authorizer` on each connection. It gives each table that SQLite reads or writes. The study
joined each one to the address of its request, and compared them with the cards. The program is no part of the product.

| App | Addresses asked | Tables of a query that the card does not have | Table names on the cards that SQLite saw |
| --- | --- | --- | --- |
| msgboard, by its own tests | 122 of 135 | 0 | 840 of 1 072 |
| backlogia, by a script that asks each address | 60 of 60, and 18 of them never with success | 0 | 57 of 83 |

- Before this proof, the lead found one gap by hand: the query of `visible_channel_ids` was missing on
  `POST /v1/me/read-all`. Its text is a constant at the top of the file, and the core dropped a use whose line is in no
  function. The place is now the line that names the constant.
- SQLite also saw tables that no query names: 11 uses by a trigger and 95 by a foreign key, in 5 addresses that delete,
  edit, post or import. The card says it in its general list: `rows that the database changes: a trigger, a view, ON DELETE`.
- The names that SQLite did not see are not proved and not wrong: no test goes there. 13 addresses of msgboard have no
  test.

# The apps with the real program

On 2026-12-30, on one Mac, the median of five runs. "Before" is `0.1.0-alpha.55`, which has no path for Python. The time
is for `map --dry-run` and for `open --out`.

| App | Addresses | With a step after the function that answers | `map`, ms | `open`, ms |
| --- | --- | --- | --- | --- |
| msgboard | 135 | 129 | 98, now 127 | 193, now 223 |
| backlogia | 60 | 58 | 145, now 155 | 156, now 167 |
| full-stack-fastapi-template | 23 | 22 | 149, now 150 | 159, now 162 |
| QuantGPT | 60 | 55 | 151, now 164 | 159, now 173 |
| open-webui | 855 | 847 | 368, now 592 | 455, now 692 |
| fastapi-realworld-example-app | 19 | 19 | 127, now 131 | 114, now 120 |
| python-microservice-fastapi | 7 | 7 | 113, now 114 | 99, now 100 |
| khoj | 106 | 86 | 173, now 199 | 252, now 244 |
| MoviePilot | 564 | 564 | 439, now 710 | 597, now 874 |
| cloud-risk-assessment-agent (Chainlit) | 1 | 0 | 137, now 136 | 139, now 144 |

- open-webui has 855 addresses here and 843 in the study above, which read the text only.
- **A large app needs more time:** MoviePilot has 564 addresses and 0.27 s more. The program reads the body of each function,
  and before it read only the routes.
- The first run of open-webui needed 5.4 s. A line such as `rows = rows[1:]` gives a name a part of itself, and the search
  went through all these lines again at each depth. Now it does not go into a value that it is in. The facts are the same.

# What is built

| Stage | State |
| --- | --- |
| 0. More than one way in | Built in the core. A reader gives each way in with its app and the one that it starts too. Without such a fact, the way in is the file of the most routes, as before: no picture of the other languages changes. |
| 1. The way of a request | Built: the outline, the names, the steps, the ways in and the tables of SQL text. |
| 2. The gaps | Built. The line under the picture and the text of "Addresses to check" name the library for each App. The card of an address names it only when each App with an address has it, because its words are one list for the repository. An import of `text` or of a session says nothing about tables, so it gives no words. |
| 2b. The proof with SQLite, and a query with an unknown text | Built, see above. |
| 2c. The apps with the real program | Built, see above. |
| 3. The example | `testdata/examples/python-request-board`, with the answers written by hand before the program ran. All steps and tables were right at the first run. The router in a list was not: this gave the rule above. |
