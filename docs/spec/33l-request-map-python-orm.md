---
type: Spec
title: "ikarita spec 33l — the tables of SQLAlchemy and SQLModel"
description: "The second step for Python: the tables that a class of SQLAlchemy or SQLModel makes, what counts as a read and as a write of a row, each with a line of a public app; what stays a gap and its words; and the plan judged on six public apps and on the statements that SQLAlchemy sent in the tests of two of them."
tags: [ikarita, spec, reader, python, page]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-30T05:29:24+09:00" }
---

Step 1 ([33k](/spec/33k-request-map-python.md)) gives an app with an ORM the path of each request, and the words
`the tables of SQLAlchemy are not read yet`. This file is the plan of step 2: the tables. The path, the picture, the card and the
checks are the ones of step 1, and nothing of them changes. It is for SQLAlchemy and for SQLModel, which is made
on it, in an app with FastAPI. Django models are step 3. Peewee, Tortoise ORM and Pony stay a gap with their name.

# Which class is a table (D1147)

| Form | A real line | The table |
| --- | --- | --- |
| a class with `__tablename__` | QuantGPT, `quantgpt/models.py:31`, `__tablename__ = "users"` | `users` |
| a base that the app makes | open-webui, `class Tag(Base)`, with `Base = declarative_base(…)` in another file | the text of `__tablename__` |
| SQLModel | full-stack-fastapi-template, `class User(UserBase, table=True)` | the name of the class in small letters, `user`, except with `__tablename__` |
| a base that gives the name | MoviePilot, `app/db/base.py:181`, `def __tablename__(cls): return str(cls.__name__).lower()` | the name of the class in small letters |
| Core | python-microservice-fastapi, `movie-service/app/api/db.py:13`, `movies = Table('movies', metadata, …)` | the first text |

- A class counts only when its bases lead to SQLAlchemy or SQLModel. `class UserPublic(UserBase)` is the form of an answer, and no
  table. A class with `__abstract__ = True` is no table.
- A base that makes the name in another way, for example `camel_to_snake(cls.__name__)`, gives a table with an unknown name. The map
  names no table for it, and says so.
- The card of a table has its place, its columns and its foreign keys, from `Column`, `mapped_column`, `Field(foreign_key=…)` and
  `ForeignKey(…)`, also the ones of its bases.
- The first sentence of the docstring of the class says what the table is for (D1152, 36b). A docstring that only repeats the name,
  for example `User model.`, and the one of a base say nothing about this table.
- A text of SQL in the same app (`text("SELECT … FROM users")`) finds these tables too.

# What is a read, and what is a write (D1148)

In a function that a request reaches:

| The code | A real line | It is |
| --- | --- | --- |
| a class in `select`, `query`, `get`, `join`, `outerjoin`, `select_from`, `exists` | open-webui, `models/tags.py:185`, `select(Tag).join(ResourceTag, …)` | a read of each class |
| a column of a class in any expression | open-webui, `models/tags.py:102`, `ResourceTag.resource_type == resource_type` | a read, except when it is only a condition of the `update` or `delete` of this table |
| `insert(X)`, `update(X)`, `delete(X)`, also of a dialect | open-webui, `models/tags.py:112`, `delete(Tag)` | a write of `X`; other tables in it are reads |
| `X.__table__.delete()`, `movies.insert()`, `query(X).delete()` | QuantGPT, `routes/sessions.py:127` | a write |
| `session.add(x)`, `add_all`, `merge`, `delete`, `bulk_…` | QuantGPT, `routes/sessions.py:43`, `db.add(session)` | a write of the table of `x` |
| **a new value for a field of a row** | QuantGPT, `routes/sessions.py:98`, `session.name = req.name` | a write: SQLAlchemy sends the `UPDATE` at the commit |
| `session.refresh(x)` | full-stack-fastapi-template, `crud.py:16` | a read |

**The table of a row** comes from the code, as the type of an object in step 1: `User(…)`, `User.model_validate(…)`, a written type
(`db_user: User`), what a function gives (`-> User | None`), `session.get(Item, id)`, and the first class of the `select` or
the `query` that gives it, also through `scalars().first()` and a `for`.

A function can write a table **and** read it in another query: then the map says both. Only the conditions of the query that
writes are no read of their own, also when they are in a name before it (open-webui, `models/tags.py:102`).

`isinstance(x, User)` and `response_model=User` are no read. A row that the code makes and never gives to a session is no write.

# What SQLAlchemy does by itself (D1149)

The statements of the tests showed these rules (see the proof below).

- `relationship("Task", lazy="selectin")` reads the tasks with each session, also when the function names no task. The same for
  `joined`, `subquery` and `immediate`, and on through the relations of the task. It counts when the code reads whole rows, not for
  `select(Session.id)`.
- `user.items` reads the table of the relation, and a table between the two (`secondary`, `link_model`).
- `session.delete(user)` reads the tables whose rows point to this one. With `cascade="all, delete-orphan"` or
  `cascade_delete=True` it writes them too.

The code says these, but not in the function: no line of it names the table. So the relation is a step of its own, with the place of
`relationship("Task", lazy="selectin")`. The card has both places: the function that reads the sessions, and the line of the relation, which
says why the tasks are there. A relation that the function names (`user.items`) has the line of the function.

# A method of a base (D1150)

In MoviePilot, `Subscribe.get(db, id)` is `Base.get`, with `select(cls)`. The base has no table. So a use of `cls` or `self` in a method
of a base belongs to **the class of the call**, and its place is the line of the call. Without this rule, each class would use the
tables of all the others.

# What stays a gap, and the words

| The gap | A real line | The words |
| --- | --- | --- |
| `session.delete(x)` with an unknown `x` | open-webui, `models/functions.py:215`, `session.delete(existing[id])` | `The map cannot name the table of 1 query.` (35a) |
| a repository with the class in a value: `select(self.model)` | the form `CRUDBase(User)` of many templates | the same words |
| a class whose table name the code makes when it runs | `camel_to_snake(cls.__name__)` | the same words, and a line in "What the map did not look for" |
| **objects that come through a `Protocol`** | MoviePilot, `repository_port: SubscriptionStagingPort = Depends(…)` | a new line of the App, below |
| the read of a row again after a commit, in the answer | full-stack-fastapi-template, `private.py`, `return user` | none: the card has the table as a write |
| jobs, events and `event.listens_for` | — | the general list of the card |

**MoviePilot has 45 tables, and no request reaches one of them** in the plan. Its routes get their objects through 292 `Protocol`
classes. 95 of them have one class with the same methods, 136 have more than one, and the code that chooses runs at the start. The map must
not be silent, and must not look as if nobody uses the tables. The line under the picture then says what the map cannot do:
`430 URLs in 53 files · the map cannot follow them to the 45 tables`. "What the map did not look for" has the reason, with one real place:
`the objects that an app gets through a Protocol class: the map does not follow their methods`. The card of an address says `The map finds no table.
Perhaps it uses some.` The box of the database has no `0 of 45 tables`. Each app has this form when the code makes tables and no
request of it reaches one. An app whose requests reach some of them keeps `36 of 37 tables`. To follow a `Protocol` with one class is a step of its own,
after step 2: it changes the path, not the tables.

# The plan on six public apps

A study program has the rules above. It takes the functions and the steps of each request from the real program, so the path is the
one of step 1. It reads the text only, and is no part of the product.

| App | Addresses | They reach a table | Tables of the code | Reached |
| --- | --- | --- | --- | --- |
| open-webui | 855 | 844 | 62 | 61 (the program: 62) |
| QuantGPT | 60 | 33 | 10 | 9 |
| full-stack-fastapi-template | 23 | 22 | 2 | 2 |
| python-microservice-fastapi | 7 | 7 | 2 | 2 |
| cloud-risk-assessment-agent | 1 | 0 | 1 | 0 |
| MoviePilot | 564 | 0 | 45 | 0 |

- **open-webui:** the 11 addresses with no table are right, by hand: the version, the health, the manifest and the fixed answers of
  SCIM. The table that no request reaches is `document_chunk`, of a store for vectors that only a setting chooses.
  Its study has 748 different facts. 28 of them, chosen by chance, were read by hand against the code: 28 are true.
- **QuantGPT:** `verification_codes` has a class, and no code uses it.
- Only 1 write of a row in all six apps has no table (`existing[id]`, above).
- The other two apps of step 1 have no table of SQLAlchemy that a class makes: fastapi-realworld-example-app has `aiosql`, khoj has Django.

# The proof with the statements

As for SQLite in step 1, the program itself must say it. SQLAlchemy has an event for each statement that it sends
(`before_cursor_execute`). The tests of two apps ran in a copy, on SQLite in the memory, and the study joined each statement to the
address of its request.

| App | Addresses asked | Uses in the statements | Missing in the plan | Uses of the plan that a statement showed |
| --- | --- | --- | --- | --- |
| full-stack-fastapi-template | 20 of 22 with a table | 41 | 1 | 40 of 41 |
| QuantGPT | 21 of 60 | 27 | 0 | 27 of 52 |

- The one that is missing is a **read** of `user` after a commit, on `POST /private/users/`. The card has the write of `user`.
- The uses that no statement showed are not wrong. Each one was read by hand: a test did not go there (`cancel` with a task that
  runs), there was no row (`reports` of a session with no task), or the work ran in a thread of its own, where the study
  cannot know the address (`tasks` of `/wq-brain/submit`).
- A first version of the study had no rule for `refresh`, and 2 uses were missing in QuantGPT. The reads of `lazy="selectin"` are in
  the statements of each address that lists sessions, and no line of these functions names `tasks`.
- 39 addresses of QuantGPT have no test. For the real program, a script asks each of them, as for backlogia in step 1.

# The program against the plan

The real program gives each use that the study found, on all six apps. In open-webui it finds one table more: 62 of 62. A class that
is a field of a store (`self.session.query(DocumentChunk)`) gives it.

- **The statements of QuantGPT, asked by a script.** With rows in each table, the script asked 59 of its 60 addresses; the last one gives
  the files of the website. Together with the tests of the app, the statements have 65 uses of a table. **None of them is missing on the map.**
  The map has 81 uses for the addresses that gave an answer, and the statements showed 60 of them. The other 21 need the market data of a
  service, or an account of one, and the script has no way out of the computer.
- **The statements of full-stack-fastapi-template:** 41 uses, and the one read after a commit is missing, as in the plan.
- **What it does not know:** in open-webui, 4 queries have no table: 3 with the name of the table in a text, and 1 that selects from
  a query that the caller gives.
- **About 1 of 100 uses has the line of the function, not its own line:** a column in a comparison with no call around it, for example
  `return {"tags": [tag.name for tag in tool.tags]}`.
- **The apps with no SQLAlchemy** (msgboard, backlogia, fastapi-realworld-example-app, khoj) have the same path, the same tables and the same words
  as before.
- **The time of `map`,** against `0.1.0-alpha.55`, where Python had no path: 0.29 s more for open-webui (855 addresses) and 0.31 s more for
  MoviePilot (564). Step 1 had 0.22 s and 0.27 s. The small apps have 0 to 0.03 s.

# The order of work

1. The outline: `x.name = value`, the arguments of a class (`table=True`), and its columns.
2. The classes that are tables, with their columns and keys, in the same schema as the SQL text.
3. The uses in a function, then the method of a base, then the relations.
4. The words of the gaps. The words "are not read yet" stay for Django models, Peewee and Tortoise ORM.
5. An example `python-request-orm` with the answers written by hand before the program runs. It has each line of the tables above, and
   the traps: a class of an answer, a base with no table, `isinstance`, two bases with the same method, two classes with one name in two
   files, `aliased(User)`, an import with another name, an async session, and a function that writes a table and reads it too.
6. The six apps with the real program, against the study and against the statements; then the times of `map` and `open`. The time
   of an app with no ORM must not change.
7. The ten apps again: for the ones with no ORM, no byte of the map changes.

# The decisions

| Decision | What it says |
| --- | --- |
| D1147 | Which class is a table, and its name |
| D1148 | What is a read and what is a write; a new value for a field of a row is a write |
| D1149 | What SQLAlchemy reads and writes by itself counts, when the code says it |
| D1150 | A method of a base belongs to the class of the call |
| D1152 | The docstring of the class is the words of the author on the card of its table |
| D1151 | Objects through a `Protocol` stay a gap in step 2, with their own words |
