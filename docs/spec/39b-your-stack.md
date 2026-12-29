---
type: Spec
title: "ikarita spec 39b — your stack: the truth about tables, a table of the frameworks that a test proves, and the open questions"
description: "Parts 1 and 2 are built, in 0.1.0-alpha.57, not published yet: the map says for its own app only what it does not look for in tables and requests (I45). The table of the frameworks comes from the code, and an example repository proves each answer (I46). The questions that a person with each stack still has after its page of the Docs, the most important ones first."
tags: [ikarita, spec, site, docs, request, tables]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-30T02:12:39+09:00" }
---

The second step of the Docs ([39a](/spec/39a-two-doors.md) was the first), with
I45 and I46 of the [initiatives](/initiatives.md). Parts 1 and 2 are
built on `docs/your-stack`, in `0.1.0-alpha.57` (`0.1.0-alpha.56` was never published, D1143); part 3 has no text yet. The lead decided D1130 and D1131. The
owner has not confirmed them.

| Part | What the reader gets | Size | Bytes of page code |
| --- | --- | --- | --- |
| 1. The truth about tables (I45) | Questions 1 and 4: the first page of a map no longer denies the tables that the picture shows. It names the real limit of this app | one small commit of code, and one commit of about 390 expected files that the test writes | 0, and 0 bytes of page data |
| 2. The table from the code (I46) | All four questions, before the install: a "yes" is a promise that a test keeps | a list and a test, 7 new small example repositories, one token of the site | 0 |
| 3. The open questions | All four questions, for a person who asks "and for my app?" | six pages of text later; none of it is written yet | 0 |

Part 2 needs the list of part 1, so the order is 1, 2, 3.

# 1. The truth about tables (I45)

## What is wrong today

`GENERAL` in `crates/core/src/not_looked_for.rs` has 12 lines, and each map gets
all of them. Three are wrong or not useful for many apps:

| The line of today | Why it is wrong |
| --- | --- |
| `SQL tables` | The map shows the tables of CakePHP, Laravel, Rails, Next.js, Axum and Go |
| `the difference between a read and a write` | The map says `can read` and `can write` for all of these except Rails |
| `the path of a request in an app of a framework other than CakePHP, Laravel, …` | It is true, but a person with a Rails app reads a list of ten names that are not theirs |

## The rule

The three lines leave `GENERAL`, which then has 9. The core adds lines from what
it found in this repository. An App is **followed** when the map has the path of its
requests: the same fact that gives `Addresses to check`.

| The repository | The lines of its map |
| --- | --- |
| No App is followed (Django, Symfony, Express, a library, a command) | `the path of a request through the code` and `the tables of a database, and the code that reads or writes them` |
| Some Apps are followed | `the path of a request, and the tables of a database, outside the Laravel app`, or `… outside the Rails app and the Next.js app`. The names are only the frameworks that the map follows in this repository |
| Each App is followed | no such line |

A followed App adds only the limits of its own framework:

| The App | Its line | Does it exist today? |
| --- | --- | --- |
| Rails | `which code of a Rails app reads a table, and which code writes it` | new |
| Next.js | `tables of a Next.js app that do not come from Prisma or Drizzle` | new |
| Axum, Go | `tables that only a job or a command uses` | new |
| Laravel, CakePHP | `tables with no model that only a job or a command uses` | new |
| Go with ent, Bun, XORM, Squirrel or goqu | for example `tables that Go code uses through ent` | yes |
| Rust with Diesel or SeaORM | `tables of Diesel and SeaORM` | yes |
| CakePHP, Laravel | `queries of a CakePHP or a Laravel app whose table the code does not name` | yes |

The line about jobs and commands is measured. A table that only a function outside each
request uses is not on the map of an Axum and a Go example. In CakePHP and Laravel, the map
counts each table that has a model or a table class, also when only a job uses it; a table
with none is not there.

A library that an app uses is not "outside": the requests pass its code. The list of the
readers says which Apps the requests pass, and the core takes it from there.

For example, the list of a Rails app loses `SQL tables`, `the difference between a
read and a write` and the ten names, and gets one line about its own code.

## What changes, and what a person sees

- **In a repository with a map, only `docs/ikarita/README.md` changes**, one time. The
  other pages do not have these lines. Each release changes this file already, because it
  has the version of the tool. So the update costs no more files than each other update.
- **`ikarita check` after the update** says what it says after each release today: the note
  `the map was made by ikarita <old>, and this is ikarita <new>. Run "ikarita map" and
  commit to update the map.`, `docs/ikarita/README.md` as `different`, and the exit code 1.
  The next commit with the hook also updates it. There is no new message.
- The interactive page does not change: it shows only the lines that have a place in the
  code (D186), and the new lines have none.
- The format of the map data stays 10: the lines are text, not a new key.
- **In this repository**: `docs/ikarita/README.md`, 194 `README.md` and 194 `map.json` of
  `testdata/examples`, in a commit of their own. The saved snapshots of old versions do not change.
- `/docs/limits#not-there`: its list comes from `GENERAL`, so it gets shorter. The two
  sentences that corrected it are gone. A short text says what a map adds for its own apps, and
  leads to the table of part 2.

**Not proposed: a line on the card of each App that is not followed.** It is possible with no page
code, because a line with a place shows under `Not looked for here`. But it adds data to
each page, and the card of a change already says that the map does not compare that App.

## The tests

1. One example for each row of the two tables: its lines, and none of the others.
2. No map of an App in Rails has the name of another framework.
3. Each new text is in the list that the test of safe markdown reads.

# 2. The table of the frameworks, from the code (I46)

## The form

A file of its own, `crates/core/src/frameworks.rs`: one row for each framework, and one answer
for each fact.

```rust
pub enum Answer {
    Yes,
    For(&'static str),   // "with the tables of Prisma and Drizzle"
    NotYet,
    No(&'static str),    // "a box for each top folder"
}
```

A `Framework` has its name, the pattern of its routes, its column on the page, its answer for each
`MapFact`, and `proofs`: the folders of `testdata/examples`.

- **The rows**: CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo,
  gorilla/mux, and "another framework". Frameworks with the same column have the same
  answers, so the page keeps its six columns.
- **The facts** are the eight rows of the page of today: the path of a request; Addresses to
  check; Follow one address; Where and why the code changed; Different now; Where a table is
  made; the columns of a table and a query to copy; the tables that a foreign key joins.
- `Which code can read or write a table` is a ninth fact, and a new row of the page. This answer was
  only in a sentence of the limits.
- `/docs/frameworks`, the short table of the guide page Start and the one of `README.md`
  come from it, as the help and the number of services do now (D1129). A test compares the README,
  which has no build step.
- It is data for the site and for texts. No code decides from it what the map does: the map keeps
  its own facts, and the test compares the two.

## The test

`tests/examples/frameworks.rs` makes the map of each example of `proofs`, with no git, as the
other tests of the examples do. The two facts that need a change take the pair `<name>-before` and
`<name>`, as `example-shop` has it.

| Fact | What the test looks for |
| --- | --- |
| The path of a request | the picture of an App has the stations of a request, and a route has the pattern of the framework |
| Addresses to check | a file whose code a request of the framework runs |
| Can read, can write | one table that is read and one that is written |
| Follow one address | one address of the framework has a way with a table |
| Different now | the pair gives an address with a new table; a `not yet` with no pair fails when the map compares the App |
| Where a table is made | one table with the file and the line |
| Columns, foreign keys | one table with a list of each |
| Where and why the code changed | it comes from git and not from a framework: `why-check.spec.js` opens changes of the examples of Rust, Rails, Django and Next.js |

The five routers of Go have one example, which has routes of each one. The path and the
addresses are tested for each router; the tables are the same code for all.

**It fails in both directions.** A `Yes` with no such fact fails, and so does a `NotYet` that has the
fact. So the page cannot promise too much, and a new feature cannot stay hidden. For each `Yes`, the
test needs an example. A `Yes` with no example does not pass.

## The "yes" that had no example, and what proves them now

"By hand" means that a person or an agent wrote the expected answer from the code before the
program ran, so it proves more than a file that the program wrote.

| The "yes" | The proof before | The proof now, by hand |
| --- | --- | --- |
| Next.js with Prisma: one address | tests of the reader | `js-next-prisma`, `way.txt` |
| Laravel: Different now | none in Laravel | the pair `php-laravel-migrations`, `differs.txt` |
| CakePHP: Different now | none in CakePHP | the pair `php-cakephp-migrations`, `differs.txt` |
| Laravel, CakePHP: where a table is made | tests of the reader | the same pairs, `tables.txt` |
| Axum: Different now | the browser tests, which change the example while they run | the pair `rust-request-migrations`, `differs.txt` |
| Axum: the foreign keys | the same | the same pair, `tables.txt` |
| Rails: Addresses to check | expected files that the program wrote | `ruby-rails-workshop`, `to-check.txt`: ten files and their addresses |

The draft named five of them. The test found the two of Axum when it ran for the first time. All
the answers by hand were equal to the ones of the program at its first run; only the form of some
lines in the files was corrected.

The examples of the workshops stay as they are, because the pictures of the site come from them.

# 3. The open questions of each stack

I read the pages as a person who has that app. **Text** means that the map has the answer and
the page does not say it. **Map** means that the map does not have it, so the page can only say so.
"To check" means that I did not prove the answer.

## For each stack

1. **What will my first map look like?** (text) No page shows one picture of an app of its stack.
   Each has a link to a public example, at the end of a long page.
2. **My routes or my tables are not there. What do I do?** (text) No page of a stack says how to
   find the reason.
3. **What can I ask of the map after an agent changed my app?** (text) The pages say what the map
   reads, not which question it answers: the four questions of the brief are not on them.
4. **What does "can read" mean, and can I trust it?** (text) No page of a stack explains it; the pages of the frameworks and of Impact do.

## Laravel, CakePHP and Symfony

1. **Laravel: which address starts this job or this event, and what does the job change?** (map) The
   page says it only as a limit of the list.
2. **Laravel: where are the pages of Filament, or of a sign-in package?** (map) Only a half sentence. For an
   app that is mostly Filament, the map has few routes, and the page does not say this first.
3. **Symfony: what do I have, and what not?** (text) Its facts are in five sections. One place must say:
   routes, files and schedules yes; the path of a request and tables no.
4. **Laravel: which code reads and writes a table?** (text) The page does not say that a click on an address
   gives it, nor `Different now`, nor where a table is made.
5. **What do I see in WordPress, Drupal or Magento?** (text) Only that hooks give no line.

## Next.js, TypeScript and JavaScript

1. **I use Supabase. What is left for me?** (map) The page says that the map has mostly gaps, in the last
   line of a table. It must be near the top.
2. **I have React with Vite, and no Next.js.** (text) The page does not name this common app: components,
   lines, calls to the API, and no path of a request.
3. **My API is Express, Hono, Fastify or NestJS.** (map) The first three are in the limits; NestJS is
   nowhere. The page does not say what the map still gives: files, lines and services.
4. **My database is in a package of a monorepo.** (map) It is common, and it is only in a row of a table.
5. **Which way of tables does Next.js have after a change?** (text) That `Different now` is not there yet is
   only on the page of the frameworks.

## Rails and Ruby

1. **Which action writes this table?** (map) The most important question after a change by an agent. The page says no in
   the third point of a long list.
2. **What happens when I click a route?** (map) The way of one address is not there yet. What a person can do in place
   of it, `Addresses to check` and Impact, is not explained as the answer.
3. **Which code puts a job in the queue, and what does the job do?** (to check) The page has only schedules, and not the
   jobs in `app/jobs`.
4. **Where is my sign-in with Devise?** (map) The routes are not read. The page names `devise_for` and not what is left.
5. **Turbo and Stimulus: which page uses this controller?** (to check) The page has only the pins.

## Python

1. **Which view reads or writes this model?** (map) There are no tables and no path of a request. The page does not say
   how to come near the answer: Impact on the file of the model.
2. **When does the path of a request come?** (text) The page says "yet", with no order of the work.
3. **What is best for my framework?** (text) Django, FastAPI and Flask share each paragraph, so a person must
   find their own half sentences.
4. **Which code starts this Celery task?** (to check) Only its schedule has a sentence.
5. **The Django admin and the signals?** (map) The signals are in the limits; the admin is nowhere.

## Rust

1. **Which routes does my app have, and where do I see them?** (text) The page has no example of an address, and no word on
   nested routers.
2. **I do not have a web app.** (text) The map shows the commands of clap, the commands of Tauri and the tools of an MCP
   server, and examples prove it. **The page names none of them.**
3. **I use Diesel or SeaORM. What is left?** (text) Four limits say what is missing, and no line says that the path and the
   pages stay.
4. **What do my jobs and spawned tasks do?** (map) The page has no word on them, and their tables are not on the map.
5. **Actix or Rocket: when?** (text) Only that they have boxes.

## Go

1. **Which addresses write this table?** (text) The map has it. The page has one sentence on tables and does not explain
   `can read` and `can write`.
2. **I use sqlc or pgx.** (text) The example of the tests has code of sqlc, and its tables are on the map. The page does not name sqlc.
   pgx is to check.
3. **Where do I see my routes?** (text) No example of an address.
4. **I have a program with cobra.** (text) The map shows its commands, and an example proves it. The page does not name them.
5. **When does the way of one address come?** (text) Only "not there yet".

## The page of the frameworks

1. **My framework is not in the table. Is the tool useful for me?** (text) The last column is seven times "no" and does not
   say what the map has: the parts, the lines, the services, the history and Impact.
2. **What does each row give me?** (text) The rows are names of functions, not questions of a person.
3. **I have two frameworks in one repository.** (text) There is no word on it, and the map handles each App by itself.

## The five that I would answer first

1. My routes or my tables are not there: what do I do (each stack).
2. What is left for a framework that is not followed: Symfony, Django, Express, Actix.
3. Commands, Tauri and MCP on the Rust and the Go page: the map has them and nobody can know it.
4. `can read`, `can write` and sqlc on the Go page, and tables after a change on the PHP page.
5. The limits that decide if a person can use the tool, at the top: Supabase, Filament, "which action writes" in Rails.

Numbers 1 to 4 are mostly text. The work on the map that would help the most people is the way of
one address in Rails, and the path of a request in Python (I47 and I48, not decided).

# The next step

The texts for these five are written for `0.1.0-alpha.57`, on `feat/no-silent-gaps`: `/docs/not-on-the-map`, a section of
`/docs/frameworks`, and the pages of the stacks. The true reasons for number 1 are in
[39c](/spec/39c-routes-or-tables-missing.md). The other questions stay here.
