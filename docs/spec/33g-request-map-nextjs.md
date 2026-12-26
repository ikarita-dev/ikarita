---
type: Spec
title: "ikarita spec 33g — the path of a request in a Next.js app"
description: "The first picture of a Next.js app: the folder that is its own addresses, the code that runs before it, the folders that it asks, the pieces of its pages and the way back from the browser; the facts of the JavaScript reader behind it, which apps it covers, what the map does not follow, the addresses to check after a change, the example js-next-workshop and the comparison with three public apps."
tags: [ikarita, spec, reader, javascript, nextjs, picture]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-26T14:35:00+09:00" }
---

[33a](/spec/33a-request-map.md) and [33b](/spec/33b-request-map-work.md) say
how the picture of a request works. This file says what is different for
Next.js. It is a part of initiative I9. The owner accepted the form of the
picture on 2026-12-25.

# What a person sees

In CakePHP, Laravel and Rails, a file of routes names the code that answers. In
Next.js the folder is the address: `app/repairs/[id]/page.tsx` answers
`/repairs/7`. One folder is the way in, the code that answers and the pages.

| Station | In a Next.js app |
| --- | --- |
| The way in, the answer and the pages | `app/` or `pages/`, also in `src/` |
| Before the way in | `proxy.ts` or `middleware.ts` |
| The data | the folder with the most files that ask the database |
| The pieces of the pages | a folder at the top that is mostly JSX, and that a page imports |

**The folder is the address** (D910). `app/` is one open frame. Each folder in
it is a row at its own depth, with its address at the right: `[id]/` below
`repairs/`, and `/repairs/[id]`. No legend is necessary. The frame opens the
folders with the most pages first, while it has room. A closed folder says what
is in it: `11 pages`, `42 URLs`, `/dashboard · +3 below`.

**A page with other code is one row** (D911). `/repairs/new · + actions.ts` says
that a file beside the page answers its form. With more than one other file:
`+ 2 files`. A click opens the folder.

**The lines follow the request.**

1. `request` goes to `proxy.ts`, which `runs` the folder of the addresses. With
   no such file, `request` goes to the folder.
2. The folder `asks` the data, `runs` other code and `shows` the pieces of the
   pages.
3. The pieces come back from the browser: `requests` (D912). The line shows when
   the code of the browser calls an address or a server action of the app.

A line between two other folders shows with a click. The word `requests` gets its place
before the other words between the two columns.

**A folder at the top that calls a service, or that reads a content folder,
has a box** (D913),
with its number of files. In Next.js no folder name says where the data goes. So a blog shows `app/` that
`runs` `lib/`, and `lib/` that `reads content`.

**The folder of the helpers is open when it hides a way** (D977). `lib/` was one
box, so a person did not see which file signs a person in, and which file
sends the e-mail. Now it is an open frame when the code gives one of these two:

- a way from a file that sets up a sign-in library to a file that calls a service, or
- two or more files that call a service.

Only one folder opens: one with such a way before one with no way, then the
one with the most files that call a service. Else the folder stays one box.
It also stays one box when the open picture is higher than 1 300 points: with very many boxes
outside the app, a person could not read it (`formbricks/formbricks`).

| Order of the rows | The words of the row |
| --- | --- |
| 1. The way: the file that sets up the sign-in library, then the files between it and the service, then the file that calls the service | `signs in`, `2 e-mail functions`, `sends e-mails` |
| 2. The other files that call a service, by their path | `takes payments`, `asks GitHub` |
| 3. The files that ask the database, while there is room | `asks orders +2`, or `asks the database` |
| The rest | `+37 more`, which opens the folder |

- The frame has at most 8 rows and at most 6 lines between them. With 12 rows,
  the picture of a real app was too small to read.
- A file is there because of what its code does, never because of its name. It
  stays in its folder: the row `email/sendEmail.ts` has its path from `lib/`.
- `2 e-mail functions` counts the exported functions that reach the file that sends.
  When an export is no function, or when the file passes on another file, the count is not
  certain: the row says `4 files use it`.
- The line from the sign-in says what is at the end of its way: `sends e-mails`. The
  line from a row to its service has no word, because the row says it.
- The services of the rows stand below the open folder. The first row has the box
  at the right: its line is the outer one, so the lines do not cross. The other boxes
  outside the app are at the left (D978). When the services
  need more than two rows there, their part of the room gets wider, to the left.

**Browser or server** (D914). A file whose first line is `"use client"` runs in
the browser. The box of the pieces says `4 files, 2 run in the browser`, and the row of
a page says `browser`. The number is a minimum: a file with no such line also
runs in the browser when a file of the browser imports it.

**The map is no part of the app** (D915). The folder of the committed map,
`docs/ikarita/`, has no box, for each framework. Its row in the list "Parts" says
`the map`. A folder `docs/` with other documents keeps its box.

# The facts of the JavaScript reader

| Fact | From | Exact |
| --- | --- | --- |
| `runs-route` | the file before the routes, to the folders that its `matcher` names | yes |
| `shows-page` | a page that imports a piece | yes |
| `calls-route` | a call with a fixed path that one route answers | yes |
| `calls` | the same with a part that only the run gives, or with a base of a client | no |
| `calls-action` | a file of the browser that imports a server action, or a form that gets one | yes |
| `calls` | a component that gets a server action from a page | no |
| `runs-in` of a file | `"use client"` gives `browser`, `"use server"` gives `server` | |
| the tables | below | |

Two more facts are only for the picture, and are not in the map data (D977):

- **This file sets up a sign-in library.** It calls the function that sets it up, or it writes
  the options with their type. The libraries are Better Auth, NextAuth (Auth.js),
  Clerk, AuthKit of WorkOS, Auth0 and Lucia. A file that calls a function of a package of the
  repository counts too, when this function sets up the library. A file that only asks for the
  session, or that names a type of a parameter, does not count.
- **How many exported functions of a file reach another file.**

The new facts are `calls-route`, `calls-action` and `runs-in`. The format of the map data is
`10` (02c).

## The calls of an address

The reader reads the first argument of a call as a path (D916). It follows a
name of the same file, a template, `+`, the two branches of a condition and a
function that gives the path. A part that only the run gives is a hole:
`/api/teams/…/members`. What comes after `?` or `#` does not count.

These calls count:

1. The names of a request (22a): `fetch`, `axios.get`, `get(…)`, `post(…)`.
2. `useSWR(path, …)`: its first argument is the address.
3. `useQuery` needs no rule: the call is in its `queryFn`.
4. A function of the app that passes its first parameter on to a request:
   `useUpdateQuery("/teams/join")`. The reader finds these functions by their code, not by
   a list of names. Two functions with one name and different code prove nothing.

One route answers a path, as in Next.js: a fixed word wins over `[id]`, and
`[id]` wins over `[...all]`. A hole matches `[id]`. A hole never matches a
fixed word, because the code can mean another one. When two routes are equal, the map
says nothing.

**When a call is exact** (D917). The path is fixed, and nothing can put another
text before it: the call is `fetch`, or a function of the app that gives `fetch` a fixed
start and its parameter (`` fetch(`/api${path}`) ``). A path with a hole is approximate: the
value can have more than one word. A path that has a route only with
`/api` before it is approximate too, when the code does not prove this start. This is so
when a client takes its base from a setting (`process.env.basePath`) or from
`axios.create`. The reader tries `/api` only for such a client, and only when the path
alone has no route.

## The server actions

A file with `"use server"` at its top gives functions that the browser can
call (D918). A file with `"use client"` that imports one can only call it, so
the relation is exact. A `<form action={pay}>`, also with `pay.bind(null, id)`, is
exact too. When a page gives the function to a component (`<RepairForm
action={startRepair} />`), the component calls it: this is approximate, because the reader
does not follow the property.

## The matcher

`export const config = { matcher: … }` says for which addresses the code runs
(D919). The reader compares each pattern with the address of each page and
route: `/bikes/:path*`, `/bikes/:id`, `/(.*)` and `/((?!api|_next).*)`. The
relation goes to the largest folder whose addresses all match. With no `matcher`, or
with a pattern that the reader does not know, it goes to the folder of the addresses. The card
and the pages of the map name the pattern. The box says only `runs before the routes`.

## The tables

- The models of Prisma, with the name in `@@map`.
- `pgTable`, `mysqlTable` and `sqliteTable` of Drizzle, with their first
  argument.
- A query counts when the name of its model or table is in a schema of the
  app: `prisma.repair.findMany`, `db.select().from(repairs)`.

A file that takes only a type from `@prisma/client` asks nothing, and has no line to the
database.

# Which apps it covers

| Kind of Next.js app | The picture |
| --- | --- |
| App Router, in `app/` or `src/app/` | Complete |
| Pages Router, in `pages/` or `src/pages/` | Complete. A server action does not exist there |
| The two routers in one app | Two frames |
| An app in a folder of a monorepo | Its own picture, in its App |
| Data with Prisma or Drizzle | The tables, and the code that asks them |
| Data with another library, with SQL as text or with a service such as Supabase | The service or the database and its line; no table names |
| Data that another program gives (`fetch` of a backend) | The addresses outside, as in 22a |
| A blog or a site with its text in files | The content folder, and the code that reads it |
| Only static pages | The frame and the pieces; no database |
| A route outside the folders: `rewrites`, `redirects`, a custom server | Not read |
| Remix, SvelteKit, Nuxt, Astro | No such picture yet. The general entry of D782 says it |

The host changes nothing: the map is the same for an app on Vercel, in Docker or
on a server.

# What the map does not say

- A call whose path has a variable in the place of a fixed word
  (`` get(`/websites/${id}/${type}s`) ``), or whose address comes from a property, an
  object or a function. The map says it: `calls to a route of a Next.js app with
  a variable in place of a fixed word, or with an address from a property, an object or a
  function` (D920).
- The layouts around a page: the picture does not show them. The addresses to
  check do.
- A server action inside a component (`"use server"` in a function): it is in
  the same file, so no relation shows it.
- A route in a hidden folder (`.well-known/`), and a page that shows over another one
  (`@modal/(.)photo`): its address is already there.
- A sign-in that the app writes by hand, or with a library that is not in the list above: the
  row does not say `signs in`. The files that call a service have their rows.
- What a sign-in library does with the functions in its options. A line between two rows says
  that one file uses the other.
- The way of one address (I4).

# The addresses to check

The section of [33a](/spec/33a-request-map.md) is on the card in the views Impact
and Change, and on the pages of the committed map (D921). A page is an address
too, with no method: `/repairs/[id]`.

**A request uses:**

1. The code that answers: the page, or the function of the method (`GET`) in a
   `route.ts`. One file with `GET` and `POST` has two different ways.
2. **Each name that this code takes from another file,** and what this name uses. A
   file `index.ts` that only passes names on does not join the files behind it. A
   function that the code does not take is not on the way. A type is nothing: it
   is gone when the app runs.
3. For a page, the `layout`, `template` and `loading` of its folder and of each
   folder above it, or `_app` and `_document` (D922). `error` and `not-found` show only
   sometimes: approximate.
4. The code before the routes, when its `matcher` names the address. With a pattern
   that the reader does not know: approximate.
5. **A server action:** a page uses it when the page, or a piece of it, takes its name.
6. **A call of an address** from the browser: the page uses the code of this
   address too. The step is exact when the call is exact (D917), and goes to the method
   that the call names (`axios.post`). With only one method in the file, it is this one. When
   the code does not say the method, each one is approximate.

A name of a whole module (`import * as db`) leads only to the functions that the code
takes from it. When the code gives the whole module away, or when the map cannot find the
name in the file, the complete file is approximate.

**The card has one row for each address** (D923): the address at the left, `page` or the
methods at the right. The file has no row of its own, because each address has a file. A
list with more than 16 rows says a folder one time when all its addresses use the
file: `/websites/… · 26 routes`. When each address of the app uses it, there is one row:
`Every address · 12 routes`. A click opens such a row. The title, the boxes, `+N more`
and the number in such a row count paths: `GET` and `POST` of one path are one address
(D939). The card of one change ([36a](/spec/36a-where-and-why.md)) has the same rows. In the picture, a row with its own
address keeps it under a mark and has no number of routes.

**What the list can miss** is one sentence at its end: `An address that uses it only through
a URL that the code makes from a variable, a rewrite or a job is not in this list.` A setting
(`next.config`) and a file of styles are no code on the map, so they have no list.

# The example

In the example, `lib/` opens because two files call a service: `mail.ts` and `payments.ts`. The
way from a sign-in is in tests of the reader and of the picture, with made files.

`testdata/examples/js-next-workshop` is the bike workshop of 33f in Next.js: 10
pages, 2 addresses with no page, 4 server actions, a `proxy.ts` with a
`matcher`, 6 tables with Drizzle, Stripe and an SMTP server. Each part has a
description: the files in their comments, the others in
`docs/ikarita/descriptions/`. Its questions are in
`tests/browser/specs/find.spec.js`.

# The comparison with public apps

The maps of three public apps, read only, on 2026-12-25. The code was compared
by a text search and by reading.

| | nextjs/saas-starter | boxyhq/saas-starter-kit | umami |
| --- | --- | --- | --- |
| Style | App Router, server actions, Drizzle | Pages Router, Prisma | App Router in `src/`, Prisma |
| Pages, map and files | 8 of 8 | 31 of 31 | 62 of 64 |
| Files with an address and no page | 4 of 4 | 42 of 42 | 163 of 164 |
| Tables | 5 | 15 | 29 |
| Calls of an address: relations | 4, exact | 42, 15 of them exact | 153, approximate |
| Calls that are missing | 0 | 3 | about 10 |
| Calls that are wrong | 0 | 0 | 0 |
| Server actions | 10 of 10 | none | none |
| Files that say `"use client"` | 12 of 12 | none | 116 of 116 |

**The addresses to check** of the same apps and of the example. The TypeScript compiler
followed each name from each address, and the two lists were compared, file by file and
address by address:

| | the example | nextjs/saas-starter | boxyhq/saas-starter-kit | umami |
| --- | --- | --- | --- | --- |
| Addresses, one for each method | 12 | 12 | 73 | 278 |
| Pairs of an address and a file: exact | 84 | 161 | 2 684 | 14 906 |
| Exact and wrong | 0 | 0 | 0 | 0 |
| Found by the compiler and missing | 0 | 0 | 0 | 0 |
| Approximate | 0 | 8 | 130 | 5 280 |

- "Wrong" is a pair that neither the compiler, nor a call of an address, a file that passes
  names on or the code before the routes explains.
- The compiler does not follow a call of an address. The calls that are missing in the table
  above (3 and about 10) are missing here too.
- In umami, the approximate pairs come from its approximate calls.

About the calls:

- umami has only approximate calls: its client takes the start of the path from
  two settings, with `/api` as the default. The code does not prove the start.
- One call of umami asks an address that no route answers.
- The missing calls are the ones of "What the map does not say".

# The decisions

D910 to D924, D977, D978 and D995, in [the decisions](/decisions.md).

The way of one address of such an app is in
[35c](/spec/35c-follow-one-address-nextjs.md).
