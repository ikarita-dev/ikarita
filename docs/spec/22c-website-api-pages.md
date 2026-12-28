---
type: Spec
title: "ikarita spec — the line from a website to its API, and the pages and routes of frameworks"
description: "How 0.1.0-alpha.8 draws a dashed line from a file of a website that calls a path of its own site (fetch('/api/…')) to the part that serves that path, exactly when the line is drawn and when it is not; and how the TypeScript and JavaScript reader lists the pages and the route handlers of Next.js (app router and pages router), Astro and SvelteKit from their file names, with the route path as label, so that a Vercel cron also reaches its route file. The third of four files on 0.1.0-alpha.8."
tags: [ikarita, spec, alpha-8]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-28T20:14:00+09:00" }
---

This file is the third of four files on `0.1.0-alpha.8`. It has two
parts: the pages and routes of frameworks first, because the line from a
website to its API uses the routes.

# The pages and routes of frameworks

## What the map shows

A page and a route are **items in a list of their part, not boxes**
(D33, D312). The reader gives them as the `pages` and the `entryPoints`
of 02b; the card and the committed page of the App already list the items
of each part inside it, with the owner and the place (12e, 09c,
"Entry points and pages"). So a Next.js App shows each page and each
route, and the box of the App gets the badges `REST` and `Page` (D242).

| Item | Kind of item | Label | Place |
| --- | --- | --- | --- |
| A page | `Page`, the pattern of its framework | the route path (below), `/blog/[slug]` | the file, line null |
| A route handler | an entry point of the interface `rest` | `<METHOD> <route path>`, `POST /api/orders`; one item for each method | the file, the line of the export of the method |

- **The owner** of an item is the deepest part that contains its file
  (02b): the file part of a code file (`page.tsx`, `route.ts`) or of a
  component file (`index.astro`, `+page.svelte`, since `0.1.0-alpha.12`,
  D384); for a file that is no part (`.md`, `.mdx`, `.html`), the deepest
  folder part that contains it, else the App (as an HTML page, 19b).
- The label of a page of a framework is its route path, not the path of
  its file (a change of 02b, "The fields"); the place gives the file.
- The order of 02b holds: the entry points by interface, label, place;
  the pages by label, place.

## The route path

The route path is made from the folders below the routes folder of the
framework, joined with `/`, with `/` before them; the routes folder itself
is `/`. **A dynamic segment shows as the code writes it** (D313): `[id]`,
`[...slug]`, `[[...slug]]`, `[id=int]`. Reason: the reader of the map
knows the framework, and a rewrite to `:id` or `{id}` would hide which
segment is optional or a catch-all.

| Folder name | Next.js app router | SvelteKit | Astro and the Next.js pages router |
| --- | --- | --- | --- |
| `(shop)`: a group | left out of the path | left out of the path | a normal segment |
| `@modal`: a slot | left out of the path | — | a normal segment |
| `_lib`: a private folder | no item in it | a normal segment | no item in it |
| `(.)photo`, `(..)photo`, `(...)photo`: an intercepting route | no item in it: it shows a route of another place | — | — |
| `[id]`, `[...slug]`, `[[...slug]]`, `[id=int]` | as written | as written | as written |

## The patterns

Eight new patterns of the reader `js` (03c), each on an App whose word
(19a, "The word") is the word of its framework. The unit of a JavaScript
pattern is one App: its kept files and the list of its files.

| Identifier | Gives | App word | Files |
| --- | --- | --- | --- |
| `next-app-page` | `page` | `Next.js app` | `page.js`, `.jsx`, `.ts`, `.tsx`, `.md`, `.mdx` under the app folder |
| `next-app-route` | `rest` | `Next.js app` | `route.js`, `.jsx`, `.ts`, `.tsx` under the app folder (`.jsx` and `.tsx`: D1109). A route that makes a picture often has `.tsx` |
| `next-pages-page` | `page` | `Next.js app` | each file `.js`, `.jsx`, `.ts`, `.tsx`, `.mdx` under the pages folder, outside `api/` |
| `next-pages-api` | `rest` | `Next.js app` | each such file under `api/` of the pages folder |
| `astro-page` | `page` | `Astro website` | each file `.astro`, `.md`, `.mdx`, `.html` under `src/pages/` |
| `astro-endpoint` | `rest` | `Astro website` | each file `.js`, `.ts` under `src/pages/` |
| `sveltekit-page` | `page` | `SvelteKit app` | `+page.svelte` under `src/routes/` |
| `sveltekit-endpoint` | `rest` | `SvelteKit app` | `+server.js`, `+server.ts` under `src/routes/` |
| `nuxt-page` | `page` | `Nuxt app` | each `.vue`, `.js`, `.jsx`, `.ts`, `.tsx` file under the pages folder (25b, D384) |

- **The app folder** of Next.js is `app/` in the App folder; when it is
  not there, `src/app/`. **The pages folder** is `pages/`, else
  `src/pages/`. An App can have both routers.
- **A file name:** in the pages router and Astro, the path is the file
  path without its last extension (`feed.xml.ts` gives `/feed.xml`), and
  a last segment `index` is left out (`blog/index.tsx` gives `/blog`). A
  file or folder whose name starts with `_` gives no item (`_app.tsx`,
  `_document.tsx`, `_draft.astro`). In the app router and SvelteKit, the
  folder gives the path and the file name is fixed.
- **Not a page:** the other special files of the app router (`layout`,
  `template`, `loading`, `error`, `not-found`, `default`, `sitemap`,
  `robots`, `icon`, `opengraph-image`, `manifest`) and of SvelteKit
  (`+layout`, `+error`, `+page.ts`, `+page.server.ts`).
- **A left-out file is no item**: a test, a story, a file in a folder that
  19b leaves out (`*.test.tsx` under `app/`).
- **The HTML pages of an Astro website:** a file under `src/pages/` gets
  only its `astro-page` item, not the `html-page` item of 19b.

## A static file

**From `0.1.0-alpha.8`** (D333): a framework serves each file of its
static folder at `/`, so the label of an HTML page (`html-page`, 19b) in
that folder is the path that the website serves: the path in the folder,
with `/` before it, without the name of the folder. The place stays the
path of the file.

| App word | Static folder | File | Label |
| --- | --- | --- | --- |
| `Next.js app` | `public/` | `public/help/forms/contact.html` | `/help/forms/contact.html` |
| `Astro website` | `public/` | `public/guide/start.html` | `/guide/start.html` |
| `SvelteKit app` | `static/` | `static/help/faq.html` | `/help/faq.html` |
| `Nuxt app`, `React Router app`, `Vite website` | `public/` | `public/terms.html` | `/terms.html` |

- The static folder is a part inside the App, and the page is on it, not
  on the App ([28a](/spec/28a-content-and-static-folders.md), D506).
- The static folder is in the App folder. Another HTML page keeps the
  path from the App folder (19b): `index.html`, `app/index.html`.
- The reader does not read a configuration that changes the folder
  (`publicDir` of Vite, `kit.files.assets` of SvelteKit): then the label
  is the path from the App folder. The other App words (`website`,
  `Angular app`, `Electron app`) have no static folder.
- Before, the label was `public/help/forms/contact.html`: a path that
  the website does not serve.

## The methods of a route

The `rest` patterns read the exports of the file, at its top:
`export function GET`, `export async function GET`, `export const GET =
…`, `export const { GET, POST } = …`, `export { handler as GET }`,
`export { GET } from "./x"`.

| Pattern | Methods (the name of the export) | Label |
| --- | --- | --- |
| `next-app-route` | `GET`, `HEAD`, `POST`, `PUT`, `DELETE`, `PATCH`, `OPTIONS` | the name |
| `next-pages-api` | none: the default export answers each method | `ANY` (02b), the line of the default export |
| `astro-endpoint` | `GET`, `POST`, `PUT`, `PATCH`, `DELETE`, `ALL`; and the old names `get`, `post`, `put`, `patch`, `del`, `all` | the name in capitals; `del` gives `DELETE`; `ALL` gives `ANY` |
| `sveltekit-endpoint` | `GET`, `HEAD`, `POST`, `PUT`, `DELETE`, `PATCH`, `OPTIONS`, `fallback` | the name; `fallback` gives `ANY` |

A route file with none of these exports (for example only `export * from
"./x"`) gives no entry point, and the entry `route files whose methods the
map cannot read`, with the place of the file.

## Examples

From the example `js-pattern-next` of ticket 26:

| File | Item |
| --- | --- |
| `app/page.tsx` | page `/` |
| `app/(shop)/cart/page.tsx` | page `/cart` |
| `app/blog/[slug]/page.tsx` | page `/blog/[slug]` |
| `app/docs/[[...path]]/page.mdx` | page `/docs/[[...path]]`, owner the folder `app`: an `.mdx` file is no part, and the folder `app/docs/[[...path]]` holds no code file, so it is no part (19b) |
| `app/@modal/(.)photo/[id]/page.tsx` | none: an intercepting route |
| `app/_lib/page.tsx` | none: a private folder |
| `app/api/orders/route.ts` with `export async function GET` and `export async function POST` | `GET /api/orders`, `POST /api/orders` |
| `app/api/auth/[...all]/route.ts` with `export const { GET, POST } = handler(auth)` | `GET /api/auth/[...all]`, `POST /api/auth/[...all]` |
| `app/layout.tsx`, `app/sitemap.ts` | none |
| `legacy/pages/index.tsx`, `legacy/pages/blog/[id].tsx`, `legacy/pages/_app.tsx` (a second Next.js App in `legacy/`) | `/`, `/blog/[id]`, none |
| `legacy/pages/api/hello.ts` | `ANY /api/hello` |
| `public/help/forms/contact.html` | page `/help/forms/contact.html` (`html-page`, D333) |

## How many items the card shows

See [22d](/spec/22d-addresses-view.md), "The card": the first 30 items,
then `and N more` (D314). The committed page lists each item.

# The line from a website to its API

## The fact

The JavaScript reader gives a new list in its `Facts` (03a):

```text
PathCallFact { from: StableName, path: string, open: bool,
               method: string | null, place: Place }
```

The reader gives a `PathCallFact` for each **request call** (22a, the
names of JavaScript) in a kept file of an App with the output `website`
(19a), when the head (22a) of its first argument is a string that starts
with `/` and not with `//`:

- `path` is the text of that string up to the first `?`, `#` or
  substitution (`` `/api/places?type=${t}` `` gives `/api/places`);
- `open` is true when a substitution comes before a `?` or a `#`
  (`` `/api/v1/items/${id}` `` gives `/api/v1/items/`, open);
- `method` (D482) is the method in capitals: the name of the call
  (`axios.post` gives `POST`), else the literal string of the key
  `method` of the options object (`{ method: "post" }` gives `POST`),
  else `GET` when the call has no options or options with no `method`.
  It is null when the options are not an object literal, or have a
  spread or a `method` that is not a literal;
- one fact for each `from`, `path` and `method`, with the lowest line.

Only the path and its literal start are kept, never a value of a
substitution. A call with a full address is an address (22a), not a path.

## The server of a website

For a file F of a website App A, the core finds the **servers** of A
(D310):

1. **A Worker that serves A.** Each part S that has a relation
   `served-folder` or `served-folder-above` (19d) to A, or to a folder part
   that contains F.
2. **A Worker in the same App.** Each `ServedFact` (19d) that gave no
   relation because its two ends are one part or one contains the other,
   when its served folder is in A: the part that owns its `main` (19d,
   "From").
3. **The framework of A.** When A has the word `Next.js app`,
   `Astro website`, `SvelteKit app` or `Rails app`: A itself. The
   browser code of a Rails app is joined into it (D423), so its files are
   files of the Rails app, which counts as a website for this rule
   (27e, D421, D480). A Laravel, a Symfony and a CakePHP app do the same
   from `0.1.0-alpha.22` ([31f](/spec/31f-php-jobs-addresses.md), D584).

4. **An App beside A** ([32g](/spec/32g-python-jobs-addresses.md), D639,
   D708), when the cases 1 to 3 give no route for the path: the one other App
   of level 1 that has a route for it. The first word of that route is a
   fixed text. An App of Next.js, Astro or SvelteKit is no such App. With two
   that can answer there is no line, and the entry `calls of a website that
   two or more apps can answer`. A `Django project`, a `FastAPI app` and a
   `Flask app` are also servers of the JavaScript in their own box, as in
   case 3.

A server is never F and never a part that contains F; such a server only
counts for the match below.

## The match of a path

The **routes** of a server are the entry points of the interface `rest`
of the server and of each part inside it. A route matches the path of a
fact when, segment by segment (the `/` between them; an empty segment does
not count):

- a segment of the route is equal to the segment of the path, or is
  dynamic: `[x]`, `[x=m]`, `[[x]]`, `{x}`, `<x>`, `<int:x>`, `:x`, `$x`;
- a catch-all segment of the route (`[...x]`, `{*x}`, `*x`, `<path:x>`,
  `{x:path}`) matches the
  rest of the path, one segment or more; `[[...x]]` also matches none;
- a closed path has as many segments as the route; an **open** path
  can have fewer, and its last segment only has to be the start of the
  segment of the route (`/api/v1/items/` matches `PATCH
  /api/v1/items/{id}`).

The method breaks a tie only (D482): when the routes that match have two
or more owners and the call has a method, only the routes of that method
and the routes `ANY` count. A call whose method is null keeps all the
routes. With one owner, the method is not compared.

## When the line is drawn

For each `PathCallFact` of F, and each server S (D310, D311):

| Case | Line |
| --- | --- |
| The routes that match have one owner P, and P is not F and does not contain F | F → P |
| Else, S is case 1 or 2 | F → S |
| Else (case 3: the framework of A, with no route or several owners) | none |

- The relation has the fact `calls`, `found.name` = the path, and is
  **not exact**: dashed (D48). A path in a call does not prove that the
  call runs, and a match by a dynamic segment can be the wrong route.
- **No line, and the entry** `calls of a website to a path that no part
  of the map serves`, with the place of the first such call of each App,
  when A has no server at all (a Vite website whose API is deployed on its
  own, with a proxy that the map does not read).
- **No line, and no entry**, when the call is not in a website App, when
  the string does not start with `/`, when the head is not a fixed string
  (`fetch(path)` with a parameter `path`), or when the function is no
  request name (`send("PATCH", "/api/v1/…")`). These are not facts that
  the map missed in a way it can name in one place.
- Two Workers that serve one website give two lines from F.

## Examples

| Repository | Call | Line |
| --- | --- | --- |
| A Rust Worker `crates/api` with `assets.directory = "web/dist"`; `web/src/forecast.ts` has `` fetch(`/api/forecast${q}`) `` | `/api/forecast`, open | `web/src/forecast.ts` → `crate:api` (case 1; the crate has no route of a pattern) |
| A Next.js App; `components/SignupForm.tsx` has `fetch("/api/signup", …)`; `app/api/signup/route.ts` exports `POST` | `/api/signup` | `SignupForm.tsx` → `js-file:…/app/api/signup/route.ts` (case 3, one owner) |
| The same App; `fetch("/api/missing")` | | none (case 3, no route) |
| A package with a Vite website and a Worker in one App: `wrangler.jsonc` with `main: "worker/index.ts"`, `assets.directory: "./dist"`; `src/app.ts` has `fetch("/api/items")` | `/api/items` | `src/app.ts` → `js-file:worker/index.ts` (case 2) |
| A Vite website `web/` that no Wrangler file serves; `fetch("/api/x")` | | none; the entry, at the call |
| An axum Worker that serves `web`, with the route `GET /api/orders/{id}` in `src/orders.rs`; `fetch(`/api/orders/${id}`)` | `/api/orders/`, open | `web/src/…` → `module orders` of the crate (one owner) |

On the first picture the line goes from the box of the website to the box
of the Worker, dashed. When the Worker also serves the website, the two
boxes have two lines, one each way (08b draws a pair in a cycle).

# The line from a Vercel cron to its route

The `runs` relation of a Vercel cron job (21c) goes to the App of its
`vercel.json`. From `0.1.0-alpha.8`, when the routes of that App (the
`rest` entry points of the App and of each part inside it) match the
cron path, closed, and have one owner, the relation goes to that owner,
the route file (D315). It stays exact when each segment is equal, and is
approximate when a dynamic segment matched: then its fact is `calls`, not
`runs`, because `runs` is always exact (D321). Else it stays on the App.

# What the map did not look for

| Text | Reader or step | Place |
| --- | --- | --- |
| `route files whose methods the map cannot read` | the `rest` patterns of `js` | the file |
| `calls of a website to a path that no part of the map serves` | the core | the first such call of each App |

The general entry `entry points of frameworks with no pattern` (D106)
stays: Express, Hono, Fastify, Nuxt, Remix and React Router have no
pattern in `0.1.0-alpha.8` (D312).

# The tests

- **Each pattern** (unit tests and the examples `js-pattern-next`,
  `js-pattern-astro`, `js-pattern-sveltekit`): each row of the table of
  the route path; each special file; each form of export; a route file
  with no method (the entry); a left-out file; an App with both routers;
  `app/` and `src/app/`; an Astro HTML page with one item.
- **A static file** (D333): an HTML page in `public/` of Next.js and
  Astro, in `static/` of SvelteKit (the examples above), and in `public/`
  of Nuxt, React Router and Vite (the example `js-words`); a unit test of
  each App word, a folder whose name only starts with `public`, and a
  page outside the folder.
- **The fact**: a call in a website App and in another App; each request
  name; the path of a string, of a template with a query, of an open
  template; `//cdn…` (no fact); a name bound to a path (22a, the binding).
- **The match**: each kind of segment; open and closed; one owner, two
  owners, none.
- **When the line is drawn**: each row of the table and each example
  above; a server that contains F; two servers; the entry.
- **The Vercel cron**: a route with equal segments (exact), with a
  dynamic segment (approximate), with no route (the App).

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D33, D106 | What the map shows; What the map did not look for |
| D48 | When the line is drawn |
| D79 | The patterns |
| D310, D311 | The line from a website to its API |
| D312 | What the map shows; The patterns |
| D313 | The route path |
| D314 | How many items the card shows |
| D315 | The line from a Vercel cron to its route |
| D333 | A static file; Examples |
| D1109 | The patterns |

# Related

- [Outside services found by an address](/spec/22a-addresses.md)
- [The card, the pictures and the pages of addresses](/spec/22d-addresses-view.md)
- [The website that a Worker serves](/spec/19d-served-website.md)
- [The jobs](/spec/21c-jobs.md)
- [The patterns](/spec/03c-patterns.md)
- [The content of a part](/spec/02b-part-content.md)
- [Addresses and pages (build ticket)](/build/tickets/26-addresses-and-pages.md)
