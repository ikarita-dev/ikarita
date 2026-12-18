---
type: Spec
title: "ikarita spec — addresses, website calls and pages on the card, the pictures and the committed pages"
description: "What 0.1.0-alpha.8 shows of a service found by an address, the section Used for of a service, a web address and a database, of a web address, of the line from a website to its API and of the pages of frameworks: the exact words of the card and of what is not known, the cap of the list of pages, the place in the pictures, the committed pages and what changes in the committed map of a repository, the map data format 4 and the snapshot 6, the size of the style and the script within 180 000 bytes, the speed, what waits, and the open questions. The last of four files on 0.1.0-alpha.8."
tags: [ikarita, spec, alpha-8]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-18T15:20:00+09:00" }
---

This file is the last of four files on `0.1.0-alpha.8`.
[22a](/spec/22a-addresses.md) and [22c](/spec/22c-website-api-pages.md)
say which parts, relations, facts and items the map data gets. This file
says how a person sees them. It reuses the card of
[21d](/spec/21d-services-view.md), so the page grows very little.

# The card

## Used for

The card of an outside service, a web address and a database has a
section **`Used for`** right after the head, before `Facts` (D322). It
answers the question of the person: what does the app use this for? The
code does not say it in one place, but each part that uses the service
has its own description. So the section lists these parts with their
descriptions.

- **The rows.** One row for each part that is the `from` of a relation
  of the map data to the service (the relations of the parts, not the
  lines of a picture). When a part holds another part that is such a
  `from`, only the part inside is a row: it says more. For example, a
  Next.js App has the package in its `package.json`, and its files call
  the service: the files are the rows.
- **A row** has three lines:
  1. the kind word and the label of the part, as a link to the part (as
     in `Uses`);
  2. the first sentence of its description, as its box shows it; or
     `no description in the code`;
  3. a small line with how the code reaches the service: each fact of the
     relation once, with its names, in the words of `Uses` and `Used by`
     (``address `api.zeptomail.com` ``, ``package `postgres` ``).
- **The groups.** The rows are grouped by the path of their parent: the
  labels of the parts above the row, from level 1 down, joined by ` › `,
  with a ` ›` at the end (`shop-worker › auth ›`). A folder of the
  picture (`crates/`) is not in the path: it only groups boxes. A part of
  level 1 has an empty path, so its group has no path line. The groups are
  in the order of the code (12d), and the rows in a group by label.
- **The fold** (D325). In each group, each row with a description is
  listed. When two or more rows of the group have no description, they
  become one line after the rows: ``8 more files in `db › schema` with no
  description in the code``. The word is `files` when each such row is a
  file, `modules` when each is a module, else `parts`; `more` is left out
  when the group has no row with a description (``8 files in `db › schema`
  with …``), and ``in `<path>` `` is left out when the path is empty. One
  such row alone stays a row. The parts of the fold are still in `Used
  by`.
- **No row.** `No part of the code uses it in this map.` (a D1 database
  that the code reaches only by a binding that the map does not join).
- The count chip of the heading is the number of rows, the folded rows
  included.
- A removed part (the change view) has no `Used for`.

Example, the card of ZeptoMail of a Rust Worker:

```text
USED FOR 1
shop-worker › auth ›
│ module email
│ Sends the sign-in link by email.
│ address `api.zeptomail.com`
```

**The committed page** has the same section, `## Used for`, after the list
of the facts of the part and before `## What it does`, with each row and
no fold (a Markdown page is read by a search, not by a scroll). A group
is a paragraph with its path in the code style, then a list; each item is
the link to the page of the part, its description sentence or `No
description in the code.`, and how the code reaches the service:

```markdown
## Used for

`shop-worker › auth ›`

- [module `email`](../crate/shop-worker/auth/email.md): Sends the sign-in link by email. Address `api.zeptomail.com`.
```

The text comes only from the code (D69): the descriptions, the labels,
the facts.

## The variables of a service

A service of the catalog keeps a fact `variable` only when a file of the
service reads the variable **and** its name matches a prefix of the
target, by the longest prefix of 22b (D323). A web address has no fact
`variable`: it has no prefix. So the box of `nasa.gov` never shows
`RESEND_API_KEY`, and the box of Stripe never shows `SHOP_REGION`. The
rule changes the map data, so the box, the card and the committed page
agree. The rule holds for a database of the catalog too
(`DATABASE_URL`, `PG…` for PostgreSQL).

The fact `host` is the first fact of a part, so the box of a service or a
web address shows its hosts first, then its packages and its variables.

## A service found by an address

The card of 21d, with one more fact and one more line of what is not
known. A service found by a package and by an address has one card.

## A web address

The sections of 21d for an outside service: the head, `Used for`,
`Facts`, `Not known from the code`, `Uses`, `Used by`, `Code`.

- **The head:** the label (`nasa.gov`, or the one host
  `api.zippopotam.us`), then the kind line: the sign of an
  outside service (D216) and the word `web address`.
- **Facts:** the facts of 22a, with the words below.
- **Code:** the place of `code` (the first address), then `Stable name:
  web-address:nasa.gov`.

## The words

| Where | Machine value | Words | Example |
| --- | --- | --- | --- |
| A fact of a part | `host` | `host` | `host api.nasa.gov` |
| A fact of a part | `variable` | `variable that these files read` (21d) | `variable that these files read OPENAI_API_KEY` (a service only, D323) |
| A fact of a relation | `address` | ``address `<host>` `` | ``approximate: address `api.nasa.gov` `` |
| A fact of a relation | `calls` | ``calls `<path>` `` | ``approximate: calls `/api/forecast` `` |

- The word of the fact `host` is its machine value, so the page needs no
  word for it: the page shows the name of a fact that has no word (12e).
- `address` and `calls` name their item, as `binding` and `serves` do
  (12e, "Uses, Used by").

So the card of `nasa.gov` says, under `Used by`:

```text
╌╌ module space                      (dashed)
   approximate: address `api.nasa.gov`,
                address `images-api.nasa.gov`
   crates/worker/src/space.rs:12
```

and the card of the file `forecast.ts` of a website says, under `Uses`:
`crate api`, ``approximate: calls `/api/forecast` ``.

## Not known from the code

The section of 21d. For each part with at least one fact `host` (a web
address, and a service found by an address), the page adds one line
after the lines of its role (D308):

- `Whether the code calls this address in production. The map found the address as a text in the code.`

The other lines of an outside service hold for a web address too: the
key, the purpose, the fallback, the importance. The map data does not
hold these lines (21d).

The line of the purpose changes (D324), because `Used for` now shows what
the code says about it. The new lines:

| Role | Before | Now |
| --- | --- | --- |
| Outside service | `What the app uses this service for.` | `Why the app needs this service, beyond what the descriptions of its users say.` |
| Data | `What data it keeps.` | `What data it keeps, beyond what the descriptions of its users say.` |
| Job | `What the job does.` | `Why the app needs this job, beyond what the description of the part that it runs says.` |

## Entry points and pages: the first 30

The section `Entry points and pages` of 12e lists each item of the part
and of the parts inside it. A Next.js App can have 200 pages, so the card
shows **the first 30 items**, in the order of 12e, then the rest inside a
`<details>` element whose `<summary>` is `and N more` (`and 1 more`)
(D314). It needs no script: the browser opens it with a click or with the
keyboard, and a screen reader names it as a button. The heading keeps the
count of all items. In the change view the removed items count in the 30
as each item. The committed page lists each item with no cap: a Markdown
page is read by a search, not by a scroll.

The doubt of D314: 30 is a choice of the lead. A smaller number hides
the entry points of a large Worker that today show in full; a larger one
makes a long card. The cheaper choice is no cap at all (0 bytes; the card
of today); "The size" below keeps it as the first cut.

# The pictures

The folder map does not change its form (20a, 20b). A web address is a
part of level 1 with the role `outside`, as a service (21d, D284):

| Picture | A web address |
| --- | --- |
| The first picture | inside the frame, in the band `store`, in the group of the role `outside`, sorted by part: so the services of the catalog (`service:…`) come before the web addresses (`web-address:…`) |
| A folder, an App, a part inside an App | an outside box below the frame, when a part of the picture uses it |

**The lines** follow 07b and 08b with no new rule. An address and a call
are approximate, so their lines are dashed when no exact relation is
behind them (D48). A line from a website to its Worker and the solid line
`serves` from the Worker to the website are a pair in a cycle (08b).

A box of a web address is as wide as its label (D266):
`images-api.nasa.gov` has 19 characters, under the limit of 30.

# The committed map

## The pages

| Part | Page (09a) | Example |
| --- | --- | --- |
| Web address | `outside-service/web-address-` E(site) `.md` | `outside-service/web-address-nasa.gov.md` |

- The key of `web-address:` is the site, as the catalog id is the key of
  `service:` (21d): 09a gets this kind in the same row.
- The page has the items of a service page (21d): the heading, `- Kind:
  web address`, `- Role: outside service`, `- Code:`; `## Used for`;
  `## What it does`
  with one line for each fact; `## Not known from the code` with its lines
  as a list (with the line of the host); `## Uses`, `## Used by` and
  `## Neighbours`.
- The words of the relations are the words above, as in 09b.

## What changes in the committed map of a repository

At the first `ikarita map` with `0.1.0-alpha.8` (D316):

| Repository | Change |
| --- | --- |
| Each repository | The README: the general entries `services that the code reaches by an address` and `calls over the network` get their new texts (22a). |
| With a Wrangler file with a route with no `*` | The entry `Worker routes and custom domains` leaves the README. |
| With an address of the catalog or a web address | One page for each web address; the fact `host` on the page of each such service; the `Uses` lines of the parts that call them. |
| With a website that calls its API | The `Uses` line of the file and the `Used by` line of the Worker or the route file. |
| With a Next.js, Astro or SvelteKit App | The items of `## Entry points and pages` of the App, its folders and its files. |
| With a Vercel cron and a route file | The `Used by` line moves from the page of the App to the page of the route file. |

For ikarita itself: the two general entries of the README, and one entry
`addresses whose host is not a fixed text` at `src/sharing/address.rs`
(the address of the share service is made from the name of the tool,
`format!("https://{NAME}.dev")`). This is right: the host is not a fixed
text. The code of ikarita has no other address that counts (the
addresses in it are `.invalid`, `.example` or not at the start of a
string), and it has no framework App.

For the examples: `js-one-time-helper` and `js-workspace` get the page
`/` of their Next.js App; `js-folders` has `src/app/[slug]/page.tsx` in an
App that is not Next.js, so it gets nothing; each `expected/map.json`
changes once (`"format": 4`, the general entries).

# The data

- **The map data is format 4** (02c): `address` and `calls` are new values
  of the closed list of facts of a relation (02b), and `host` is a new
  name of a fact. The kind `web-address` does not change the format by
  itself (02c). `AddressFact`, `RouteFact`, `VarAddressFact` and
  `PathCallFact` are facts of the readers, not keys of the map data.
- **The snapshot is version 6** (14a): it holds the map data of format 4.
  The view of `0.1.0-alpha.8` refuses a snapshot 5; a shared link of an
  older version keeps its own view (D84).

# The size of the style and the script

The limit is **180 000 bytes** (D286), the owner's maximum: it does not
go up (D317). `0.1.0-alpha.7` may use most of it (its card and the motion
of issue 6). The new work of `0.1.0-alpha.8` in the page:

| Item | Bytes, estimate |
| --- | --- |
| `address` and `calls` in the list of facts that name their item | 40 |
| The line of the host in `Not known from the code`, and its test of a fact `host` | 170 |
| The cap of 30 and the `<details>` of `and N more` | 250 |
| The style of the `<summary>` | 80 |
| The words `host` and `web address`, the box, the sign, the band | 0: the map data and the page of 21d have them |
| `Used for` with its groups and its fold (D322, D325) | about 3 300 |
| The fit when the card opens or closes (D326) | about 150 |
| **Total** | about 4 000 |

The page of `0.1.0-alpha.7` has 174 466 bytes, so about 5 500 bytes are
free. Measured at the build: 179 211 bytes (4 745 more, 789 free), with
the hanging indent of a long row of `Entry points and pages` and the
double click that opens the box of its first click when the fit moved
the picture. The step of D317 that the build needed: none. After the fix
round of D331 and D332 (the zoom with the card, the head of the frame,
the wheel over the card): 179 798 bytes (202 free).

Since `0.1.0-alpha.9` the limit of 180 000 bytes applies to the style and
the script of each delivery of the view, and each delivery holds only the
script files that it can run (D335, D336); the page limit of
`example-fleet` counts only the data and the HTML (D338). See
[12g](/spec/12g-page-grounds-tests.md), "The size and the speed".

**Where the bytes come from, in this order** (D317). The build measures
the page of `0.1.0-alpha.7` first, and stops after the first step that
gives room:

1. **Words that the fallback already gives.** The page shows the machine
   value of a fact that has no word (`FACT_WORDS[fact.name] ||
   fact.name`), so each entry whose word is equal to its value is dead:
   `binding`, `environment`, `producer` and `consumer` of `FACT_WORDS`, and
   `import` of `FOUND_WORDS` today (about 115 bytes), and each such entry
   that `0.1.0-alpha.7` adds (`package`, `queue`, `route`). The test of the
   words (12g) proves that each card shows the same text.
2. **The dead code scan of D262** again, on the page of `0.1.0-alpha.7`.
3. **No cap** on the list of pages (D314): minus 330 bytes; the card
   lists each item, as today.
4. **Stop and ask the owner**, with the list of what each byte does. The
   page is never minified, and the comments stay (D162).

# The speed

The goals of today stay (D318): `ikarita map` of 1 000 JavaScript files of
5 KB in at most 1 second in the release build; the first picture of
`example-fleet` in less than 300 ms; the Rust reader and the Go reader
on the repositories of ticket 22 (1 030 Rust files in 1.2 seconds, 741 Go
files in 0.44 seconds) at most 5 % slower.

- An address is one test of the first bytes of each string in the walk
  that each reader already makes (21a), with no new parse and no new file.
- The head of an argument is computed only for the arguments of a request
  call; the bindings of a file are one map by name, built in the same walk;
  a chain stops after 4 names.
- The patterns of pages work on the list of the files of an App; only a
  route file has its exports read, from the tree that the reader already
  has.
- The address join and the path join are linear in their facts; the guard
  of the own hosts is one walk of the relations for each server.
- A new test: 1 000 JavaScript files, each with a constant address, a
  `fetch` of it and a `fetch` of a path, in the time of the test of 19e.
  The build writes the measures before and after in ticket 26.

# What waits

Out of scope of `0.1.0-alpha.8` (D300, D312), with no release named:

- the routes of Express, Hono, Fastify, Nuxt, Remix and React Router
  (their routes are code, not file names; the entry of D106 stays);
- an address in a constant of another file (the request rule follows the
  names of one file); an address from a configuration file other than the
  `vars` of a Wrangler file (`vercel.json` rewrites, `next.config.*`,
  which is code);
- the own host of an App that no Wrangler route names (a Next.js App on a
  server): a Worker that calls it by its address gets a web address box,
  not a line to the App;
- the method of a call, and the full public suffix list (D306);
- the variables of a service by the function, not by the file (D319;
  D323 keeps only the variables whose name matches the service);
- the Wrangler variables of slice 9 (D309): `0.1.0-alpha.9` (D329);
- the purpose, the group, the fallback and the importance of a service
  (D287, an open question of `0.1.0-alpha.7`).

# Open questions for the owner

1. **A web address as a box** (D304, D305): a host that no catalog names
   is a box `web address` when the code passes it to a request call. Is
   the request rule strict enough, or too strict?
2. **One box for each site** (D306): `api.nasa.gov` and
   `images-api.nasa.gov` give one box `nasa.gov`. Or one box
   for each host?
3. **The first 30 items** of the list of pages (D314), or no cap?
4. **The Wrangler variables** (D309): in `0.1.0-alpha.8` (the last slice
   of ticket 26), or later? Answered: `0.1.0-alpha.9` (D329).

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D48, D266 | The pictures |
| D84 | The data |
| D162, D262, D286 | The size of the style and the script |
| D216, D283 | The card |
| D284 | The pictures; The committed map |
| D287 | What waits |
| D300 | What waits |
| D304, D305, D306, D309 | Open questions for the owner |
| D308 | Not known from the code |
| D314 | Entry points and pages: the first 30 |
| D316 | The committed map; The data |
| D317 | The size of the style and the script |
| D318 | The speed |
| D319 | What waits |
| D322, D325 | Used for |
| D323 | The variables of a service |
| D324 | Not known from the code |
| D326 | The size of the style and the script |
| D329 | What waits; Open questions for the owner |

# Related

- [Outside services found by an address](/spec/22a-addresses.md)
- [The hosts of the catalog](/spec/22b-hosts.md)
- [The line from a website to its API, and the pages of frameworks](/spec/22c-website-api-pages.md)
- [Services, databases and jobs on the card, the pictures and the pages](/spec/21d-services-view.md)
- [The interactive page: the card](/spec/12e-page-card.md)
- [The committed map: pages](/spec/09c-committed-map-pages.md)
- [Sharing: the snapshot and the link](/spec/14a-sharing.md)
- [Addresses and pages (build ticket)](/build/tickets/26-addresses-and-pages.md)
