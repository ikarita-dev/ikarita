---
type: Spec
title: "ikarita spec 36b — what an address does now that it did not do before"
description: "The card of a change says which addresses use another table, service or page, with one line for each difference, and which ones only have a changed function. The picture of an address has the signs. The name of a table opens a card with the place that makes it, the words of its author, the tables that a foreign key joins with it, its columns and a query to copy. What each language gives, what the map does not see, the data that never leaves the computer, the time and the tests."
tags: [ikarita, spec, page, local-server, request]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-30T09:25:27+09:00" }
---

The view Change says where an agent changed the code and why
([36a](/spec/36a-where-and-why.md)). A person still had to read the code to
know the effect: `Addresses to check` lists each address that can use a changed
file, and this list is often long. This part says what an address does now that
it did not do before (I12 of the [initiatives](/initiatives.md); question 3 of
the [brief](/brief.md)). The owner accepted the form from its pictures on
2026-12-26.

# What the person sees

## In the card of a change

**(D960)** After "Why", for example:

```text
Different now 1
POST /loans
+ It can now write notices.
```

- `+` is new, `−` is no longer. One line for each kind of use: it reads, writes,
  calls or shows something.
- Addresses with the same difference are together. The first 4 show.
- A use that the code does not say for sure starts with `Perhaps it can now`.
- **New on the map**: the addresses that only the later map has.
- **(D962) The map no longer finds**: the addresses that only the earlier map
  has. The app can still answer one of them, so the page never says "gone".
- **(D961) Changed, same way**: the addresses whose code changed and that use
  the same things, with the names of the changed functions (`~ loans::give_back`)
  and the sentence `A rule can be different.`
- **(D1013)** When only one of the two maps could not read a manifest, addresses
  and tables are missing in it that the app has. The part then says
  `ikarita could not read <file>:<line> after this change. So it does not know all
  differences here.` (`before this change` for the earlier map). After such a
  change, nothing is in "The map no longer finds" and no line says "no longer";
  before it, nothing is new. The other differences still show. The same sentence is in
  the card of an address.
- With no address in a list: `No address uses another table, service or page. A
  rule can be different.` The card never says that nothing changed.
- With no address in a list, and an App whose addresses the map does not compare (Rails, Next.js,
  Go) beside one that it compares, the card names both: `The map compared the addresses of api:
  none uses another table, service or page. A rule can be different.` and `The map does not compare
  the addresses of web yet.` With more than two Apps it says their number (`3 apps`). After a
  file that the map could not read, the second sentence follows the one about the file (D1015).
- A change of only documents or tests, and a change in an App whose addresses have
  no way on the map yet (Rails, Next.js, Go), have no such part, also not while
  the card waits.
- **(D968) Work that is not committed**: the page shows the code of its start. An
  agent can work while the page is open, so the card says from which moment the
  code is: `This is the code of 14:32, when the map was made.`

## In the picture of an address

**(D964)** A click on an address opens its way
([35a](/spec/35a-follow-one-address.md)) inside the change. The card has
"Different now" first. The boxes have the signs: `+ writes notices`, `− reads
3 tables`, `~ sign_in` for a changed function. A box that the address left is
red. `Close` goes back to the change.

The picture always shows the code of now. When a later change took the
difference away, the card says `A later change is different again. The picture
shows the code of now.`

## The card of a table

**(D965)** The name of a table is a link, in the lines above and in the steps of
an address. It opens a card under the line:

1. The name.
2. **(D972)** The words of the author: a comment directly above the statement, or
   `COMMENT ON TABLE`, with the source. ikarita writes no words. One word, a
   line of a tool (`+goose Up`) and code in a comment do not show. With no such
   words: `The map found no comment about this table.`
3. **(D973)** The tables that a foreign key joins with it, for example `Points to
   members, books` and `fines points to it`. For more than one:
   `34 tables point to it:` with the first 4 and `+30 more`. A table that points
   to itself says `Points to itself` one time, and it is not in the count. A
   click on a name shows the card of that table in the same place.
   **(D1166)** A table that only stands between two others says `It joins
   documents_document and documents_tag`, and then no line about a comment.
4. `Made in migrations/0001_books.sql:6`. A click opens the file at the line.
   When the table had another name there, the card says it.
5. **(D969)** `Columns`: each column with its type, as the code writes it. The
   first 12 show, the others open with a click. The button `Copy query` copies a
   `SELECT` with these columns and `LIMIT 20`. The person puts it into their own
   database program. When the browser does not copy, the card shows the query.
   The names are as the migration writes them, with its quotes: a name that needs
   quotes has them there, and PostgreSQL would not find `userId` in quotes when the
   migration has none. When a name has a sign that can end the query, for example
   `;`, there is no button: the copied text is always one `SELECT`.
6. The addresses that write it, then the ones that read it, in the code of now.

`GET /tables` has the tables that an address uses and, for the click, the ones that
foreign keys join with them.

The place is the last statement that makes the table that exists now. A table
that the migrations drop and make again has the place of the later one. When two
statements can be the one that runs, for example a dump and a migration, the card
shows both. With no place: `The map does not know where this table is made.`
Migrations of tests, fixtures and examples, and the part that undoes a
migration, do not count.

**(D969) The columns are the ones of now**: `CREATE TABLE`, then each
`ALTER TABLE` in the order of the migrations (add, drop, rename, another type).
The card says `The list of columns can be incomplete.` when the map does not know
the result:

- a statement that it cannot read, or that names a column which it does not know;
- a statement in the code of a `DO` block that changes a column: a condition
  decides if it runs. This is also so for SQL in a text (`EXECUTE`);
- two statements that make the table with other columns, for example a table with
  the same name in two schemas, or migrations for two kinds of database;
- columns that come from another table (`LIKE`, `INHERITS`, `AS SELECT`).

**(D973) The foreign keys are the ones of now**, from the same statements. The map
follows each key that is added, dropped or gets another name, also when its
column or its table goes (`CASCADE`) or gets another name. A key that the map
does not know for sure is not in the card, and the card says `The list of the
tables that it points to, or that point to it, can be incomplete.`:

- a statement in the code of a `DO` block or in a text (`EXECUTE`) that adds or
  drops a key;
- a dropped rule whose name the map cannot give to one key, for example a name
  that MySQL made (`loans_ibfk_1`), or one that is too long for PostgreSQL;
- a key to a table that no migration makes;
- two statements that make the table with other keys;
- `REFERENCES` in a column of a table with `ENGINE`: MySQL reads it and makes no
  key.

ikarita never connects to a database. It asks for no password and shows no data.

**Measured on 2026-12-26** against PostgreSQL 18, which ran the same migrations
of four Rust apps: of 197 tables, 194 lists of columns were the same as in the
database, 3 said that they can be incomplete, and none was wrong. Each copied
query ran. The foreign keys were the same for all 197 tables.

# What each language gives

The comparison and the page know no language. They need the way of an address
(35a).

| | Rust with Axum | Laravel | CakePHP | Go, Rails, the others |
| --- | --- | --- | --- | --- |
| what is different for an address | yes | yes | yes | no part in the card: the map does not have the way of an address |
| the place of a table | `CREATE TABLE` in `.sql` files and in the texts of the code | `Schema::create`, SQL in a migration, `.sql` files | `$this->table(…)->create()` of Phinx, SQL in a migration, `.sql` files | no |
| the words of its author | a comment above, `COMMENT ON TABLE` | also `$table->comment(…)` | also the option `comment` | no |
| the foreign keys of a table | yes, from the SQL | not yet: no such part in the card | not yet: no such part in the card | no |
| the columns of a table | yes, from the SQL | not yet: no such part in the card | not yet: no such part in the card | no |

For FastAPI, the first sentence of the docstring of a class of SQLAlchemy or SQLModel is the words of its author, when no
comment in SQL has some (D1152, [33l](/spec/33l-request-map-python-orm.md)): `From the text of its class, app/models.py:7`. The
places, the columns and the foreign keys come from the class too.

The tables that Diesel, SeaORM or an entity of Doctrine declares with no SQL and
no migration have no place. In a PHP migration, a name that is not a fixed text
has none, and `save()` gives none: it can also change a table that exists. The
columns and the foreign keys come from SQL only: PostgreSQL, MySQL and SQLite. A PHP app has no
`Columns` in the card yet, because the builder of its framework can change them.
Nothing looks for a change that a person makes in the database by hand. SQL
Server has no `LIMIT`: the person must change the query.

# How the map compares

- An address is the same at both points when its App, its method and its path are
  the same. The names of the parameters do not count: `/books/{id}` and
  `/books/{book}` are one address.
- The code of each function that a way names is compared with no comments, no
  empty lines and no line numbers. A function that only moved is no change. A
  new indentation is a change.
- **(D963)** The server makes the map of the commit and the one before it when a
  person selects the change. It keeps the answers, and the ways of 12 points.
- **(D968)** The server reads the code of the working folder one time, directly
  after it made the map of now, and never again. So a file that changes later
  cannot mix with the lines of the older map. A new start of `ikarita open` shows
  the new code. This read takes 0.1 to 0.8 s, and the first picture does not wait
  for it.

**The time** of `GET /differs`, on a laptop, on 2026-12-26. The card says
`The map compares the addresses …` in this time and shows its other parts. The
second time, the answer is there at once.

| Repository | Addresses | With no other work | With other builds |
| --- | --- | --- | --- |
| a Rust app with several crates | 549 | 1.0 to 1.5 s | 1.0 to 2.9 s |
| BookStack (Laravel) | 257 | 0.7 to 0.75 s | 1.3 to 1.65 s |

Three runs with no other work: six changes of the Rust app, one of BookStack.

# What never leaves the computer

**(D966)** Only the local server gives the differences (`GET /differs/<commit>`)
and the places, the columns and the foreign keys of the tables (`GET /tables`), with the key of the page
([23b](/spec/23b-local-server.md)). No snapshot, no shared map and no page of
`open --out` has them, and none has the files `/differs.js` and `/differs.css`.
The words of an author go in as text, never as HTML.

# The size

**(D967)**

| What | Bytes | Limit |
| --- | --- | --- |
| `/differs.js` and `/differs.css` | 21 073 | 21 500 (D1020) |
| `/why.js` and `/why.css` | 21 478 | 21 500 (D1023) |
| the style and the script of the local page | 223 703 | 224 000 (D997) |

# The limits

- The map does not see a rule: an address that now asks for another condition is
  in "Changed, same way", or in no list when the changed function is not one
  that the way names.
- A file that changes in the moment between the map and the read of the code, less
  than a second at the start, can still mix the two.
- A layer around the code of an address (a sign-in, a limit) is not on its way.
- The comparison has the limits of the way of an address: 35a and
  [35b](/spec/35b-follow-one-address-rust.md) name them.

# The tests

- **Rust**: `crates/core/src/differs/tests.rs` (new, no longer, a function that
  moved, a changed rule, a parameter with another name), `crates/model/src/sql/`
  (the place after a drop, a rename and two places; the words; the columns after
  each kind of statement, the foreign keys, and each cause of an open list),
  `crates/reader-rust` and `crates/reader-php` (the migrations of each
  framework), `src/serve/tests.rs` (the key, a commit that is not there),
  `tests/commands/served.rs` (nothing in the served page, in `open --out`, in
  the page in a file of `open` and in `--json`; a change after the start),
  `tests/share/share_tables.rs` (nothing in a share).
- **The browser** (`differs.spec.js`; Chromium, Firefox and WebKit): each list,
  the card before the answer, a change that the reader passes, the signs on the
  picture, the position, the card of a table (its words first, or that there are none), its foreign keys and a click on one, its columns and the copied query, a hostile comment and work that is
  not committed. `unread.spec.js`: a manifest that is broken in one commit and repaired in the next.
  `why-check.spec.js`: Rails and Next.js have no such part.

# Out of scope

- The columns and the foreign keys of the tables of PHP apps: a next step of I14.
- A connection to a database: ikarita never makes one.

# Related

- [Where and why the code changed](/spec/36a-where-and-why.md)
- [Follow one address](/spec/35a-follow-one-address.md)
- [The local server](/spec/23b-local-server.md)
- [Decisions](/decisions.md)
