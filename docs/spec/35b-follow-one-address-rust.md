---
type: Spec
title: "ikarita spec 35b — follow one address in a Rust app"
description: "What the way of one address shows for a Rust app with Axum: the facts of the reader, the words of the card, the picture, the limits that the card always names, the check with public apps, and the decisions."
tags: [ikarita, spec, page, request, rust]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-30T02:52:11+09:00" }
---

[35a](/spec/35a-follow-one-address.md) says how a person follows one address,
and what the picture and the card show. This file has what is different for a
Rust app with Axum. It uses the picture of [33c](/spec/33c-request-map-rust.md)
and the facts of [33d](/spec/33d-request-map-rust-work.md).

# What a person sees

```text
POST /visits/{id}/close
1  main.rs joins it, http.rs sends it to the code.   src/main.rs
                                                     src/visits/http.rs:7
2  http::close answers it.                           src/visits/http.rs:10
3  It can read 8 tables.
   ledger/: bookings and accounts
   visits/: visits, animals, doctors, medicines, owners and rooms
4  It can write visits and bookings.
5  Perhaps it can call Stripe.
6  The map finds no page. It can answer with data, or go to another address.
What the map does not follow
```

- **Step 1 names each file that joins the routers of the address** (D901),
  from the first one to the one with the route. So each strong box has a
  number. With more than 4 files, it names the first and the last one, and
  how many are between them.
- **More than 6 tables stand in a list by folder** (D902), for each language.
  The folder is the one whose code uses the table. When more than one folder
  uses it, it is the one that uses the fewest tables. The tables that the
  address writes are first. When the only folder is the one of the code that answers, it
  says nothing, and the list has only the tables.
- **`Perhaps it can call`** is for a service that a file of the way names
  outside its functions, for example a constant with an address (D903). The
  code of the address passes the file, and the map does not prove the call.
- **`can show`** is for the templates that the code can show.

# An answer that is not complete says so

A card with no sign looks complete to a person (D904). So the card says each
of these:

| What the map knows | What the card says |
| --- | --- |
| a query whose text or table the code does not write | `The map cannot name the table of 2 queries.` |
| the app uses a library that writes the queries, and no table shows | `The map finds no table. Perhaps it uses some. This app asks its database with diesel: the map reads only the text of SQL.` |
| always | the list `What the map does not follow` |

- **The words of the list come from the reader** (D900), because each language
  has its own limits. The snapshot has them in the key `wayLimits`.
- The libraries that write the queries: Diesel, SeaORM, sea-query, ormlite,
  rbatis, welds, sql-builder and mongodb.

# The facts of the reader

These facts are new. The others are in 33d:

- **Joined tables:** each `FROM`, `JOIN` and `USING` of a text of SQL counts.
- **A text that the code makes in pieces** (`format!`, `push_str`,
  `QueryBuilder`): the reader joins the pieces that are fixed, also when a
  `match` or an `if` chooses one. A name that the code does not write is a gap.
- **The constants of a trait** (`T::TABLE`) give the text of each
  implementation; `state.0` is the value inside a type.
- **A pattern of an enum** gives its value a type: `Job::Mail(mail)`.
- **A handler that a function gets as a parameter** gives the route its code.
- **A router that a `cfg` condition chooses** keeps its prefix. A nested
  router that the reader does not find does not hide the other routes.
- **An extractor** that the code calls itself is a step.
- **The lines of each function**, for the places of the card.

# The picture

It is the picture of 35a. These rules are for each language (D905):

- A line that many boxes share is strong only between boxes of the way.
- Words that do not fit in a box go by their rank, and never over other words:
  `reads and writes 12 tables`.
- A line goes to a service only from a box whose code names it.
- The scale is never below 50 %. In a very large picture the numbers must
  stay readable, and a person moves the picture to see the rest.
- A file of the way always has a box, also in a repository with more files than
  the list "Parts" shows.

# The check with public apps

An independent script reads the code with no part of ikarita, and follows each
address to the tables of the SQL texts.

| Public app | Addresses compared | Tables on the map | Missing | Not in the code | Addresses with a gap sign |
| --- | --- | --- | --- | --- | --- |
| realworld-axum-sqlx | 19 of 19 | 52 | 0 | 0 | 0 |
| docs.rs | 42 of 42 (12 by hand) | 118 | 0 | 0 | 8 |
| atuin | 28 of 28 (1 by hand) | 56 | 0 | 0 | 0 |
| windmill | 58 of 1 052 (2 by hand) | 1 030 | 0 | 0 | 31 |

- A table counts one time for each read and one time for each write.
- **"Not in the code" is a weak check for a part of them.** The script proves
  the step only when it knows the function for sure: 52 of 52 in
  realworld-axum-sqlx, 66 of 118 in docs.rs, 883 of 1 030 in windmill and 0
  of 56 in atuin, where a trait is between the address and the database. For
  the others it finds a function with the same name that uses the table.
- The script reads no closure as a handler. A person read these 15 in the code.
- The 58 of windmill come from 60 taken at random. Two are not compared: the
  script does not read a function of more than 400 lines, and it does not find
  one other handler.

**Two of the six public apps with Axum get no table.** crates.io (Diesel) and
matrix-authentication-service (sea-query) write no text of SQL. Most of their
routes also come from utoipa-axum and aide, which the map does not read. The
card says the library. An app with Actix, Rocket, Warp or Poem has no way of an
address.

# The tests

- Each address of `rust-request-library`: the tables in the card are the ones
  that a person found in the code.
- The file that joins the routers, 8 tables in two folders, a service that is
  `Perhaps`, and an app with Diesel.
- Each strong line is between two boxes of the way, and no text is cut.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D900 | An answer that is not complete says so |
| D901, D902, D903 | What a person sees |
| D904 | An answer that is not complete says so |
| D905 | The picture |
| D906 | the limit of the style and the script ([12g](/spec/12g-page-grounds-tests.md)) |

# Related

- [35a: follow one address](/spec/35a-follow-one-address.md)
- [33c: the picture](/spec/33c-request-map-rust.md) and
  [33d: the facts](/spec/33d-request-map-rust-work.md)
- [Sharing: the snapshot](/spec/14a-sharing.md)
