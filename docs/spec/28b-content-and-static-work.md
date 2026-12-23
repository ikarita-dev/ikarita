---
type: Spec
title: "ikarita spec 28b — content folders and static folders: the needs, the examples, the tests, the decisions and the questions"
description: "What the model, the core and the page need for the content folders and the static folders of 28a, the example repositories and the tests that the worker adds, the size of the page, the order of work, the proposed decisions D500 to D510 and the open questions for the owner. A draft: the owner has not accepted it."
tags: [ikarita, spec, content, static, map-every-piece]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-23T10:52:58+09:00" }
---

This file is the second of two files on the pieces of an app that are
not code. [28a](/spec/28a-content-and-static-folders.md) gives the rule,
the parts and the lines. This file gives the work.

# What the model, the core and the page need

## The model (`crates/model`)

| # | Need |
| --- | --- |
| 1 | Two shared kinds, `content-folder` and `static-folder`, role `data`, words `content folder` and `static folder`, as `StoreKind` shares the kinds of the data stores. |
| 2 | Three fact names: `files`, `folders` and `served-at` (in this order, the first is the fact of the box). |
| 3 | One fact kind of a relation: `reads-folder`, approximate. A static folder reuses `served-folder` (exact). |
| 4 | The check of a part (`check/part.rs`): a data part of the two folder kinds has `files`, and its `code` is the folder with no line. Today a data part has no files and has a line. |

## The core (`crates/core`)

| # | Need |
| --- | --- |
| 5 | One part for one stable name of the two folder kinds when two readers give it: the first in reader order (D74) keeps its facts; the lines of both stay. |
| 6 | The files (02b, "The files of a part"): a folder part owns the files of its folder that no code part owns. Its order of ownership comes after the code parts, so a code file stays with its code part. |
| 7 | The join of 19d, step 2.1: a served folder Y that is the path of a static folder part with no code part goes to that part. |
| 8 | The pages of the committed map: a folder part has a page with its facts and "Used by", as a data store (`pages/part_page.rs`). The README lists it in the last rows. |

## The page (`crates/view`)

The view knows only roles (D204). A folder part is a data part with
facts, so the box, the rows, the card and the section "Used by" work with
no new code. The view needs only:

| # | Need |
| --- | --- |
| 9 | The words of the three facts (`FACT_WORDS`): `files`, `folders`, `served at`. |
| 10 | The word of the line `reads-folder`: "reads". |
| 11 | The lines of "What the map does not know" of the role `data` ("Where the data is kept in production", "What the app does when it is not available") are wrong for a folder. A data part with the fact `files` shows none of them. |
| 12 | The link to the code of a folder: the link to the folder on the host (`tree`, not `blob`), or the folder in the local file list. |

**The size.** The page script and style in mode `local` are 174 054 of
180 000 bytes ([log](/log.md), 2026-12-21). The needs 9 to 12 must stay under 1 000 bytes.
The worker measures the size before and after, and reports it. No new
shape, no new colour, no new legend entry: the legend entry of the role
`data` stays.

# The examples and the tests

## New example repositories (`testdata/examples/`)

| Example | Content | The map must show |
| --- | --- | --- |
| `content-next` | A Next.js app: `content/lessons/*.mdx` (3 files), `content/glossary.md`, `lib/content.ts` with `path.join(process.cwd(), "content")`; `public/` with 2 `.svg`, 1 `.woff2`, `robots.txt`, `help/a.html` | `content-folder:content` (`files` = `3 .mdx, 1 .md`, `folders` = `lessons`), a dashed line "reads" from `js-file:lib/content.ts`; `static-folder:public` (`files` = `2 .svg, 1 .html, 1 .txt, 1 other`, `served-at` = `/`), a solid line "serves" from `js-app:.`; the page `/help/a.html` on the App as today |
| `content-astro` | An Astro website with `glob({ base: "./src/data/blog" })` and `import.meta.glob("/src/notes/*.md")` | `content-folder:src/data/blog`, `content-folder:src/notes` |
| `content-rails` | A Rails app with `Rails.root.join("content", "faq.yml")` in a model, and `public/` with `favicon.ico`, `404.html` | `content-folder:content`; `static-folder:public` with a line from the Rails app; no part `built` for `public` |
| `content-cases` | A read of `src/terms.json` (no part); a read of `tests/fixtures/a.json` (no part, left out); a read of `docs/guide.md` (no part, the owner); a read with a variable (one entry with its place); a glob `data/**/*.json`; a path that leaves the repository (nothing); `public/` with only `.gitkeep` (no part); a code file in `public/js/menu.js` that `index.html` loads (`js-folder:public` stays, and the static folder owns only the other files) | each case as written |
| `content-shared` | Two Apps (a JavaScript App and a Rails App) read the same root `content/` | one part `content-folder:content`, two lines |

The fleet example (`example-fleet`) gets no change: its page is 284 800 of
285 000 bytes. The shop example (`example-shop`) gets one `public/`
folder, so the browser tests see a static folder.

## Tests

- **Rust, per reader:** each row of the call tables of 28a ("How a reader
  finds a content folder", the first release), each start of a path
  (`process.cwd()`, `__dirname`, `Rails.root`, a plain string), each glob
  form.
- **Rust, core:** need 5 (two readers, one part), need 6 (a changed
  lesson changes only the folder part; the reading part gets "may be
  affected"), need 7 (the served line of 19d).
- **Rust, model:** the check of need 4 refuses a folder part with a line,
  and a data store with files.
- **Committed map:** the page of a folder part; the README row; the
  entry of "What the map did not look for".
- **Browser:** the first picture of `content-next` shows both boxes in
  the last rows; the card of the content folder shows its facts and
  "Used by" with `lib/content.ts` and no line of "What the map does not
  know"; the impact view of the content folder marks `lib/content.ts`.
  One picture for the owner, ink only.
- **Real repositories** (read only, outputs never in the repository): a
  Next.js app with a content folder, an Astro website, a Rails app. The
  worker reports the number of new boxes and the time of `ikarita map`
  before and after.

# The order of work

1. The owner accepts this spec and the decisions (or changes them).
2. Pictures of the map of `content-next` and of one real app, ink only,
   for the owner.
3. After the owner's yes: one worker, on `feat/content-static-a`: the
   model, the readers (JavaScript, Ruby), the core, the page, the
   examples, the tests. Release A.
4. Release B (Go, Rust, the Wrangler source folder) on its own branch
   after release A, as the owner prefers small releases.

# Out of scope

- Where the website shows a content folder (the route `/learn/…`): this
  needs to follow the code from the read to a route.
- Content that the app loads from a database, a service or a CMS: it is
  not a file of the repository. The outside services of 21a show the
  service.
- The asset pipeline of Rails (`app/assets`), and assets that a bundler
  imports (`import logo from "./logo.svg"`): they are files of the code
  part that imports them, as today.
- A configuration that moves the static folder (`publicDir`,
  `kit.files.assets`).
- One box for each file of a folder.

# Proposed decisions

The owner has not confirmed them. They go into
[decisions](/decisions.md) after the owner's yes.

| Row | Decision |
| --- | --- |
| D500 | **The map shows each piece that makes the running app: a content folder that the code reads and a static folder that a website serves, one box for each folder.** Tests, scripts, seeds, migrations, built output, third-party code and `docs/` stay off. The owner, 2026-12-20 and 2026-12-23. |
| D501 | **A content folder and a static folder are parts of the role `data`**, on level 1, with the shared kinds `content-folder` and `static-folder`, the stable name `<kind>:<path>` and the label = the path from the root of the repository. |
| D502 | **A folder part is described by its facts**: `files` (the count by extension, at most 3, then `other`), `folders` (at most 5 names) and, for a static folder, `served-at`. The description check does not count it (D52). |
| D503 | **The static folders of the first release:** `public/` of the JavaScript frameworks of D333, `static/` of SvelteKit, and `public/` of a Rails app, which is no longer left out as `built`. The line from the App is `served-folder`, exact. |
| D504 | **A content folder is found by a path that is a fixed text in a call that reads files** (the tables of 28a), resolved to the first folder from the root that holds no code part and is no App folder. The line `reads-folder` is approximate. First release: JavaScript and Ruby. |
| D505 | **One box for one folder**: a static folder that the code also reads is one part with both lines; an HTML page in it stays a page of its App (D333); a code file in it stays a code part, and the folder part owns only the other files. |
| D506 | **A folder part owns the files of its folder that no code part owns**: a changed file changes the folder part, and the parts that read or serve it get "may be affected". |
| D507 | **What the map did not look for** gets the four entries of 28a, among them `static and content folders of Go and Rust code` until the second release. |
| D508 | **Two releases**: A = JavaScript and Ruby; B = Go, Rust and the source folder of a Wrangler file. PHP gets its static folder with the PHP reader (issue 9). |
| D509 | **The page change is small**: no new shape, colour or legend entry; three fact words, one line word, no "What the map does not know" lines for a data part with the fact `files`, the link to a folder; under 1 000 bytes. |
| D510 | **Two new words in the glossary**: "Content folder" and "Static folder". The word "Data store" stays for a place declared in configuration; the role `data` holds both. |

# Open questions for the owner

1. **The role of a folder part: `data` (level 1) or `inside` (in the
   App)?** With `data`, the box is on the first picture with the
   databases, and the page needs almost no new code. With `inside`, the
   box is in the App, next to its code folders, and the first picture
   stays as today; but the page must show facts in place of a
   description for a code part, which costs code that the page does not
   have room for. In a repository with five websites, `data` adds five
   static boxes to the first picture. **Recommendation: `data`.**
2. **A `docs/` folder that the code of the app reads while it runs** (a
   documentation website that renders `docs/*.md`): off the map, or a
   content folder? Your rule keeps `docs/` off, and the reason is that it
   does not change what the app does. Here it does: the users read it.
   **Recommendation: a content folder only when a kept code part reads
   it; else `docs/` stays off.**
3. **A changed lesson marks the parts that read it as "may be affected".**
   This is the rule for each used part. A lesson change does not break
   code, but it changes what the users see. **Recommendation: keep the
   rule** (no exception for folders).

# Related

- [28a: the rule and the parts](/spec/28a-content-and-static-folders.md)
- [Handoff](/handoff.md), section 3
- [Decisions](/decisions.md)
- [Glossary](/glossary.md)
