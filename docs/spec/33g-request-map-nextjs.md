---
type: Spec
title: "ikarita spec 33g — the path of a request in a Next.js app"
description: "The first picture of a Next.js app: the folder that is its own addresses, the code that runs before it, the folders that it asks, the pieces of its pages and the way back from the browser; the facts of the JavaScript reader behind it, which apps it covers, what the map does not follow, the example js-next-workshop and the comparison with three public apps."
tags: [ikarita, spec, reader, javascript, nextjs, picture]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-25T21:08:00+09:00" }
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
- The layouts around a page: a change of `layout.tsx` changes each page below
  it, and the picture does not say so.
- A server action inside a component (`"use server"` in a function): it is in
  the same file, so no relation shows it.
- A route in a hidden folder (`.well-known/`), and a page that shows over another one
  (`@modal/(.)photo`): its address is already there.
- The addresses to check after a change, and the way of one address (I1, I4).

# The example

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

- umami has only approximate calls: its client takes the start of the path from
  two settings, with `/api` as the default. The code does not prove the start.
- One call of umami asks an address that no route answers.
- The missing calls are the ones of "What the map does not say".

# The decisions

D910 to D920, in [the decisions](/decisions.md).
