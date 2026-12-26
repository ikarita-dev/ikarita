---
type: Spec
title: "ikarita spec 35c — follow one address in a Next.js app"
description: "How the way of one address works for a Next.js app: the page and what it asks, the sign-in library, the gaps, the nearest tables, the facts of the JavaScript reader, the data, the comparison with five public apps, and what comes later."
tags: [ikarita, spec, page, request, javascript, nextjs]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-26T19:21:53+09:00" }
---

A person selects an address of a Next.js app and sees only its way, as in
[35a](/spec/35a-follow-one-address.md). This file has only what is different for
Next.js. It is initiative I21 of the [initiatives](/initiatives.md). It answers
questions 1, 2 and 4 of the brief for one address.

# The rule: an address keeps its own work

A page of Next.js often does nothing with the database itself. It asks other code: a
server action, an address of the same app, or a sign-in library. The card shows each of
these as a step of its own, with its own tables and services (D990).

```text
/sign-in
1  page.tsx shows the page.                     app/sign-in/page.tsx:1
2  It can run signIn on the server.             app/actions.ts:52
   It can read users and teams.
3  It can run signUp on the server.             app/actions.ts:109
   It can write users and teams.
```

So the card never says that a sign-in makes a team because the sign-up of the same page
does.

- The words are `It can run <action> on the server.` and `It can ask <address>.`
- An asked address or action can ask another one. Each one stands on the card one time.
- An API address has the steps of 35a: the route, the code, the tables, the services.
- `reads` and `writes` with the same tables are one sentence.
- A service has the functions between it and the address: `It can call SMTP, through
  sendMagicLink and sendEmail.`, when there are at most three.

# The sign-in library

A library such as NextAuth or Better Auth runs functions of its options: the function that
sends the e-mail, or the one that checks a person. The code of the app never calls them, so
each such step says `Perhaps`, and each step after it too (D991).

- **Only a call that starts a sign-in or a sign-up reaches the options:** `signIn` of
  NextAuth, `auth.api.signIn…` and `auth.api.signUp…` on the server, and `signIn` and
  `signUp` of the client of Better Auth. A call that only asks who is there never does. This
  is the most important rule: else each page with a session would send e-mails.
- **When the name of the call fits one option, only that one counts:** `signInMagicLink`
  runs `sendMagicLink`. Else each option that can fit counts.
- The address that the library itself answers (`/api/auth/[...all]`) can run each option.
- A sign-in that a package of the repository sets up counts too.
- **The tables of the library** (D992): when the adapter gets a schema, the card says
  `Perhaps Better Auth then uses its own tables. Perhaps it can read and write account,
  session, user and verification.` Only the tables of each sign-in count, not the ones of a
  plugin. When the app gives the library the whole database, the card says `Better Auth has
  its own tables: the map does not show which ones it uses.`

# A gap is on the card

A way with a gap never looks complete (D993). The sentences are:

| The sentence | When |
| --- | --- |
| `The map finds no table. Perhaps it uses some.` | a way with no table, no gap |
| `The map cannot name the table of 2 queries.` | a text of SQL, a call of Supabase |
| `It also reads a relation of a table that the map cannot tell.` | `include` with a variable |
| `It uses the package X: the map does not follow it.` | a package of the repository that uses a service or a database |
| `It asks an address that the map cannot tell.` | the address comes from a variable |
| `The map cannot read a part of X, and this code uses it.` | a file with code that the parser does not know |
| `The map does not find name in X.`, `The map does not know what the code uses of X.` | an import that the map cannot follow |

A package and the tables of a library have their sentence one time, at the first step that
uses them. The other gaps stand at each step. With more than three, the others are behind
`+n more gaps`.

# The packages that the way does not follow

After the last step, one quiet line names the packages that do something outside and whose
work the card does not show (D998):

```text
It also uses packages that this way does not follow: @retracedhq/retraced and svix.
```

A package is in this line when all of these are true:

- a `package.json` of the repository names it;
- code on the way calls it on the server, not in a file with `"use client"`;
- a call gives it a value of the environment (`twitter(process.env.KEY)`,
  `Redis.fromEnv()`), or `new` or a function `…Client` gets an object with a key, a token,
  an address or a host. `@vercel/edge-config` and `@vercel/kv` read their variable
  themselves, so each call of them counts;
- the card does not show its work: it is no outside service of the catalog, no engine whose
  tables the reader names, no sign-in library of the steps, and not Next.js itself.

`KEY: process.env.KEY` only passes the variable on, so a package that checks the environment
is not named. The value is never in the data. With more than 5 names, the others are behind
`+n more packages`.

| Public app | Addresses | With this line | Names, on average and at most | With no rule, on average |
| --- | --- | --- | --- | --- |
| nextjs/saas-starter | 12 | 0 | 0 | 9.1 |
| boxyhq/saas-starter-kit | 73 | 27 | 0.5, 2 | 8.5 |
| chatbot-ui | 27 | 1 | 0, 1 | 5.9 |
| dub | 336 | 299 | 4.0, 8 | 16.4 |
| formbricks | 654 | 99 | 0.2, 2 | 20.5 |

# A long list of tables

With more than 6 tables, the card shows the 6 nearest to the address first, and the others
behind `+n more tables` (D994). The nearest is the one with the fewest calls between. It is
only for Next.js: there, a function around each address reads the workspace and the person,
and these tables hid the ones of the address.

# The facts of the JavaScript reader

- **A query of Prisma** is `client.model.method`, of **Drizzle** `db.query.table.method`,
  `from(table)`, `insert(table)`. The form must be the one of the library that has the name:
  `stripe.checkout.sessions.create` is no query of a table `sessions` (D995). This was a
  fault of the published versions, also in the first picture.
- **A relation is a table too:** `include`, `with` and `select` of a query, at each depth,
  and `_count`. The names come from the Prisma schema and from `relations(…)` of Drizzle.
- **A library that always gets another fixed address** (`new OpenAI({ baseURL: "https://…" })`)
  does not call its own service. When a variable gives the address, the call is `Perhaps`.
- One function of a file does not use what another one uses. Who uses one function of an
  object (`users.find`) does not run the others.
- A file with an error of the parser keeps the statements that have none.
- **The secret rule:** names of tables, functions and packages are in the data, and no value
  of a query.

# The data

The snapshot is version 20 ([14a](/spec/14a-sharing.md)). In a row of `ways`
([35a](/spec/35a-follow-one-address.md), "The data"):

- the asked code has a number too, after the ones of the addresses. `wayPieces` has one item
  for each: null, or the sentence of a library with `{}` for the name of the function;
- a use has five new kinds: `asks` (the name is the number), `gap`, `once` (a gap that the
  card says one time) and `through` (a function before a service, with its number of steps) and
  `package` (the name of a package that the way does not follow);
- a use can have a sixth item: the addresses for which the table is one of the nearest;
- `wayStarts` has the sentence of a file that shows a page, for each App.

The core and the page name no framework and no library. The words come from the reader.

"What an address does now that it did not do before"
([36b](/spec/36b-address-before-after.md)) is off for Next.js: it does not compare the asked
code yet, so it could say "the same tables" when this is not true (D996).
In a repository with a Next.js app and an app of another framework, the card of a change says
which addresses the map compared and which not (D1015,
[36b](/spec/36b-address-before-after.md)).

# What the map does not follow

The card always has this list:

- the code around each page and before each address: a layout, the middleware or the proxy
- the tables of the plugins of a sign-in library, and its other options
- tables that only a text of SQL, a call of Supabase, a condition or a nested write names
- a service that the map does not know
- a router of tRPC, and an address that the code makes from a variable
- which function of an object or a class runs, when the code does not name it
- jobs and events that this code starts
- a package that has its own tables or calls a service
- rows that the database changes: a trigger, a view, `ON DELETE`

# How sure it is

60 addresses of four public apps (nextjs/saas-starter, boxyhq/saas-starter-kit, chatbot-ui
and dub), chosen at random with a fixed seed. An agent read the code of each one and wrote its
tables and services before it looked at the answer of the tool.

| | Tables and services |
| --- | --- |
| exact and right | 265: 234 in the list by hand, and 31 that the list did not have, right after a second look at the code |
| exact and wrong | 0 |
| `Perhaps` and right | 17 |
| `Perhaps` and not true | 1: a value at run time turns this code off |
| missing as a step, a service that the map does not follow | 67 |
| missing, other | 3, all in one address of dub whose card has a gap |

- 10 more steps say that the map cannot name the table of a query. They are gaps, not tables.
- The hand-written ways of the example found one exact step that was wrong, a call of Stripe
  as a query. It is repaired (D995).
- An earlier `Perhaps` that was not true, OpenAI for an app that always gives its library
  another address, is gone.

The 67 missing ones are Axiom, Tinybird, Vercel Edge Config, R2, Svix, Retraced, a seller of
domains and Upstash Redis. The line of the packages now names 65 of them. The other two are an address outside
that the code makes itself, and a method of a cache object that the map does not follow.

The 12 addresses that the same draw gave for formbricks are not in the comparison: 11 have a
gap for the package of the database, and one only sends the person to another address.

All addresses of five apps:

| Public app | Addresses | With tables or services and no gap | With a gap | With none |
| --- | --- | --- | --- | --- |
| nextjs/saas-starter | 12 | 11 | 0 | 1 |
| boxyhq/saas-starter-kit | 73 | 47 | 9 | 17 |
| dub | 336 | 201 | 109 | 26 |
| chatbot-ui | 27 | 2 | 21 | 4 |
| formbricks | 654 | 1 | 627 | 26 |

chatbot-ui asks its tables through Supabase. formbricks has its database in a package of the
repository. Both come later.

# The size and the speed

| | dub, before and after | formbricks, before and after |
| --- | --- | --- |
| Processor instructions of `ikarita open` | 9.7 and 10.4 thousand million | 30.7 and 34.1 |
| Processor instructions of `ikarita map` | 5.2 and 5.8 | 19.8 and 23.2 |
| Processor time of `open`, the best run | 1.31 and 1.52 s | 5.0 and 6.1 s |
| Processor time of `map`, the best run | 0.99 and 1.07 s | 4.5 and 5.6 s |
| The page in a file | 7.68 and 7.83 MB | 30.2 and 30.6 MB |

Other work ran on the computer, so the instructions are the better number.

# What comes later

1. The tables of SQL text and of Supabase, and a schema in another package.
2. The functions of the packages of the repository, the methods of objects and classes, and
   tRPC.
3. "What is different" for an address with asked code.

# The tests

- The ways of the 12 addresses and 4 actions of `js-next-workshop`, by hand
  (`expected/way.txt`), against the reader and the core; some of them in the card.
- A page with two actions; a page that only asks for the session; a gap.
- One small app for each rule of the reader; the numbers, the nearest tables and the gaps in
  the core.

# The decisions

D990 to D999, in [the decisions](/decisions.md).
