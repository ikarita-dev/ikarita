---
type: Spec
title: "ikarita spec 28b — content folders and static folders: the needs, the examples, the tests, the decisions and the questions"
description: "What the model, the core and the page need for the content folders (data parts on level 1) and the static folders (parts inside their App) of 28a, and for the fact `shown at`; the example repositories and the tests that the worker adds; the size of the page; the order of work; the decisions D500 to D512, with the answers of the owner of 2026-12-23. A draft: the spec as a whole is not accepted."
tags: [ikarita, spec, content, static, map-every-piece]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-23T15:56:09+09:00" }
---

This file is the second of two files on the pieces of an app that are
not code. [28a](/spec/28a-content-and-static-folders.md) gives the rule,
the parts, the lines and `shown at`. This file gives the work.

# What the model, the core and the page need

## The model (`crates/model`)

| # | Need |
| --- | --- |
| 1 | Two shared kinds: `content-folder` (role `data`, word `content folder`) and `static-folder` (role `inside`, word `static folder`), as `StoreKind` shares the kinds of the data stores. |
| 2 | **The rule of the description, in one function:** a code part needs a description unless it has the fact `files`. Today the core, the CLI and the page each test `role.is_code()` and `description.is_none()`; they all call the new function. |
| 3 | Four fact names: `files`, `folders`, `shown-at`, `served-at`, in this order. |
| 4 | One fact kind of a relation: `reads-folder`, approximate. |
| 5 | The check of a part (`check/part.rs`): a code part with the fact `files` can have the facts `files`, `folders` and `served-at` (today a code part has only `base-class` and `module`); a data part with the fact `files` has `files` and a `code` with no line (today a data part has no files and has a line). |

## The core (`crates/core`)

| # | Need |
| --- | --- |
| 6 | One part for one stable name `content-folder:<path>` when two readers give it: the first in reader order (D74); the lines of both stay. |
| 7 | The files (02b, "The files of a part"): a folder part owns the files of its folder that no code part owns, **also `.md` and `.mdx`**: `NeverOwned` of `files.rs` leaves them out today (D126), and in a folder part they are content. Hidden files stay never owned. A code file stays with its code part. |
| 8 | The facts `files` and `folders`, from the files that the part owns. The reader gives only the part, its folder and `served-at`. |
| 9 | The fact `shown-at` (28a, "Where the content is shown"), after the join, when all relations are known: the labels as the map has them (a route keeps `GET`), nearest first, then byte order. |
| 9b | The change data (`PartChange` of `change.rs`) of a folder part gets the list of its new, changed and removed files, in byte order, all of them (the page cuts it at 5). |
| 10 | The join of 19d, step 2.1: a served folder Y that is the path of a static folder part goes to that part. |
| 11 | The users of the rule of need 2: `describe.rs`, `levels/one_map.rs` (the count of the stage), `pages/readme.rs` and `pages/part_page.rs` (the committed map). **A folder part is in neither number of "N of M parts have no description"**: the stage, the README of the committed map and the legend leave it out of N and of M. |
| 11b | The item of `found` of a relation `reads-folder` has `name` = the label of the folder, as the item of `served-folder` (19d). |

## The CLI (`src/commands`)

| # | Need |
| --- | --- |
| 12 | The users of the rule of need 2: `check_descriptions.rs` (`ikarita check`), `map.rs` (the list at each commit), `now.rs` and `template.rs`. A static folder is never in the list of parts with no description. |

## The page (`crates/view`)

The view knows only roles and facts (D204). A content folder is a data
part with facts: the box, the rows, the card and "Used by" work with no
new code. A static folder is an inside part, so the page needs a few
lines. One helper says "a code part with the fact `files`", and these
places use it:

| # | Need | File |
| --- | --- | --- |
| 13 | The box shows the facts, not the description, and no "no description in the code" | `box.js` (`levelText`) |
| 14 | The card shows the section "Facts", not "What it does" | `card.js` (`aboutSection`) |
| 15 | The legend does not count it among the parts with no description, in N and in M | `legend.js` (`noDescriptionEntry`) |
| 16 | The template view does not offer a template for it | `template/template.js` |
| 17 | "Not known from the code" of the role `data` ("Where the data is kept in production") is wrong for a content folder: a part with the fact `files` shows none of these lines | `card.js` (`cardSections`) |
| 18 | The words of the facts `served-at` ("served at") and `shown-at` ("shown at (approximate)") | `words.js` |
| 19 | The box shows at most 2 groups of `files`, then the rest as `N other` (it adds the numbers of the other groups); the card shows the whole value | `box.js` (`boxFacts`) |
| 20 | The card shows `shown at` with one item on each line | `card.js` (`aboutSection`) |
| 21 | The line "Code" of a folder part shows the folder (`content/`) from the stable name, with a link of the form `tree/<commit>/<path>` | `card.js`, `code.js` (`placeNode`) |
| 22 | The word of a line `reads-folder` is "reads" and the label of the folder ("reads `public`"), also when the relation comes from a part inside the line on level 1 | `words.js` (`foundWords`) |
| 23 | The card of a changed folder part lists its changed files: "1 file changed: `content/lessons/lesson-07.mdx`", at most 5 paths, then `+N more` | `card.js` |

**The size.** The page script and style in mode `local` are 174 054 of
180 000 bytes ([log](/log.md), 2026-12-21). The estimate, with each
comment:

| Needs | Bytes |
| --- | --- |
| 13 to 17: the helper, its five callers, the count of the legend | about 400 |
| 18: the two fact words | about 60 |
| 19: two groups in the box | about 260 |
| 20: one item on each line | about 180 |
| 21: the folder in the line "Code", with its link | about 280 |
| 22: "reads `public`", also for a relation of a part inside | about 300 |
| 23: the changed files on the card | about 360 |
| **All** | **about 1 850** |

**This passes the old limit of 1 000 bytes.** The new limit of D511 is
2 500 bytes: `local` then stays under 176 600 of 180 000. The template
view gets about 50 bytes. The worker measures before and after and
reports both numbers. No new shape, no new colour, no new legend entry.
The data of the page of `example-fleet` does not change (it has no
folder part). The core needs (6 to 11b) are Rust code, not page code.

# The examples and the tests

## New example repositories (`testdata/examples/`)

| Example | Content | The map must show |
| --- | --- | --- |
| `content-next` | A Next.js app: `content/lessons/*.mdx` (3 files), `content/glossary.md`, `lib/content.ts` with `path.join(process.cwd(), "content")`; `app/learn/page.tsx` and `app/learn/[slug]/page.tsx` import `lib/content.ts`; `app/api/search/route.ts` (`GET`) imports it; `public/` with 2 `.svg`, 1 `.woff2`, `robots.txt`, `help/a.html` | `content-folder:content` on level 1 (`files` = `3 .mdx, 1 .md`, `folders` = `lessons`, `shown-at` = `/learn, /learn/[slug], GET /api/search`, one item on each line of the card; the line "Code" is `content/`), a dashed line "reads" from `js-file:lib/content.ts`; `static-folder:public` inside `js-app:.`, label `public` (card: `files` = `2 .svg, 1 .html, 1 .txt, 1 other`; box: `2 .svg, 1 .html, 2 other`; `served-at` = `/`), no line from the App; the page `/help/a.html` on the static folder |
| `content-astro` | An Astro website with `glob({ base: "./src/data/blog" })` in `src/content.config.ts` and `import.meta.glob("/src/notes/*.md")` in a page | `content-folder:src/data/blog`, `content-folder:src/notes`, each with `shown-at` |
| `content-rails` | A Rails app: `app/models/faq.rb` with `Rails.root.join("content", "faq.yml")`; `app/controllers/faqs_controller.rb` names `Faq`; `resources :faqs, only: :index`; `public/` with `favicon.ico`, `404.html` | `content-folder:content` with `shown-at` = `GET /faqs`; `static-folder:public` inside the Rails app; no `built` for `public` |
| `content-shared` | A root `content/`; `packages/lessons` reads it; `apps/web` (Next.js) imports `packages/lessons` in `app/learn/page.tsx`; a Rails app also reads `content/` | one part `content-folder:content`, two lines "reads"; `shown-at` has `/learn` (across Apps) and the Rails route |
| `content-cases` | A read of `src/terms.json` (no part); a read of `tests/fixtures/a.json` (no part, left out); a read of `docs/guide.md` by kept code (`content-folder:docs`); a read of `docs/old.md` only by `scripts/seed.ts` (no part); a read with a variable (one entry with its place); a glob `data/**/*.json`; a path that leaves the repository (nothing); `public/` with only `.gitkeep` (no part); `public/js/menu.js` that `index.html` loads (inside `static-folder:public`, no `js-folder:public`); a folder that only `cli.ts` reads (no `shown-at`); two files that import each other and read a folder (the walk ends); a page 7 steps away (not listed); 7 pages at one step (5 items and `+2 more`); a static folder that `lib/prices.ts` reads (one box, one line "reads"); a static folder of `apps/shop` that `apps/web/lib/prices.ts` reads (on level 1 the line from `apps/web` to `apps/shop` says "reads `public`"); a changed `content/lessons/lesson-07.mdx` and 6 other changed lessons (the content folder changes; its card lists 5 paths and `+2 more`; `lib/content.ts` gets "may be affected") | each case as written |

The fleet example (`example-fleet`) gets no change: its page is 284 800 of
285 000 bytes. The shop example (`example-shop`) gets one `public/`
folder and one `content/` folder, so the browser tests see both kinds.

## Tests

- **Rust, per reader:** each row of the call tables of 28a (the first
  release), each start of a path (`process.cwd()`, `__dirname`,
  `Rails.root`, a plain string), each glob form, the static folder of
  each App word, the static folder in the place of `js-folder:public`.
- **Rust, core:** need 6 (two readers, one part); need 7 (a changed
  lesson changes only the content folder, and the reading part gets "may
  be affected"); need 9 (each case of `shown-at`: the order, the limit of
  5, the 6 steps, a cycle, across Apps, a relation to an App, a Rails
  route, no page, the relations that the walk does not follow); need 10.
- **Rust, model:** the checks of need 5; the rule of need 2.
- **CLI:** `ikarita check` and the list at each commit never name a
  static folder.
- **Committed map:** the page of each kind; the README row; the entries
  of "What the map did not look for".
- **Browser:** the first picture of `content-next` shows the content
  folder in the last rows; the App opens and shows the static folder with
  its facts and no "no description in the code"; the card of each kind
  shows "Facts" and no "Not known from the code"; the legend count does
  not change; the impact view of the content folder marks
  `lib/content.ts`. One picture for the owner, ink only.
- **Real repositories** (read only, outputs never in the repository): a
  Next.js app with a content folder, an Astro website, a Rails app. The
  worker reports the new boxes, each `shown-at`, and the time of
  `ikarita map` before and after.

# The order of work

1. The owner accepts this spec and the decisions (or changes them).
2. Pictures of the map of `content-next` and of one real app, ink only,
   for the owner.
3. After the owner's yes: one worker, on `feat/content-static-a`: the
   model, the readers (JavaScript, Ruby), the core, the CLI, the page,
   the examples, the tests. Release A.
4. Release B (Go, Rust, the Wrangler source folder) on its own branch
   after release A: the owner prefers small releases.

# Out of scope

- Content that the app loads from a database, a service or a CMS: it is
  not a file of the repository. The outside services of 21a show the
  service.
- The asset pipeline of Rails (`app/assets`), and assets that a bundler
  imports (`import logo from "./logo.svg"`): they are files of the code
  part that imports them, as today.
- A configuration that moves the static folder (`publicDir`,
  `kit.files.assets`).
- The links from a template or a page to a file of a static folder: the
  readers do not read the content of templates.
- One box for each file of a folder.

# Proposed decisions

They go into [decisions](/decisions.md) when the owner accepts the spec.

| Row | Decision |
| --- | --- |
| D500 | **The map shows each piece that makes the running app: a content folder that kept code reads and a static folder that a website serves, one box for each folder.** Tests, scripts, seeds, migrations, built output and third-party code stay off. `docs/` is a content folder only when kept code reads it while the app runs; else it stays off. The owner on 2026-12-20; **`docs/` confirmed by the owner on 2026-12-23.** |
| D501 | **A static folder is a part inside the App that serves it** (role `inside`, kind `static-folder`, label = the name of the folder, stable name `static-folder:<path>`). It belongs to one website, as a `package.json` in a Rails folder is a part inside the Rails app. It takes the place of the folder part of its path (`js-folder:public`). No line from its App: the App contains it. **Confirmed by the owner on 2026-12-23**, also the rule of no line from the own App. |
| D502 | **A content folder is a data part on level 1** (role `data`, kind `content-folder`, label = its path from the root, stable name `content-folder:<path>`), because several Apps can read it. **Confirmed by the owner on 2026-12-23.** |
| D503 | **A folder part is described by its facts**: `files`, `folders`, and `served-at` or `shown-at`. One rule in the model: a code part needs a description unless it has the fact `files`. `ikarita check`, the counts, the template and the page use it. Proposed by the lead. **Confirmed by the owner on 2026-12-23:** the box shows at most 2 groups of `files` and the card all of them; the line "Code" of the card shows the folder (`content/`) with a link to it; a folder part is in neither number of "N of M parts have no description". |
| D504 | **The static folders of the first release:** `public/` of the JavaScript frameworks of D333, `static/` of SvelteKit, and `public/` of a Rails app, which is no longer left out as `built`. A Worker of another App keeps its line "serves". Proposed by the lead. |
| D505 | **A content folder is found by a path that is a fixed text in a call that reads files** (the tables of 28a), resolved to the first folder from the root that holds no code part and is no App folder. The line `reads-folder` is approximate. A read from a left-out file is no read. First release: JavaScript and Ruby. Proposed by the lead. |
| D506 | **One box for one folder**: a static folder that the code also reads is the static folder inside its App, with the line "reads" (also from another App); an HTML page in it is a page of the static folder; a code file in it is a part inside the static folder. **The one box confirmed by the owner on 2026-12-23**; the rest proposed by the lead. The word of a line to a static folder names it ("reads `public`"), also on level 1 where the line goes to the App: **confirmed by the owner on 2026-12-23**. |
| D507 | **A folder part owns the files of its folder that no code part owns, also `.md` and `.mdx`** (D126 stays for each other part). A changed lesson changes the content folder, and each part that reads it gets "may be affected" (the general rule, no exception). The card of a changed folder part lists its changed files, in byte order, at most 5, then `+N more`. **Confirmed by the owner on 2026-12-23.** |
| D508 | **A content folder has the fact `shown at`: the pages (label with `/` first) and the REST routes that the core reaches from the parts that read it**, by "used by" through `import`, `use-line`, `path`, `go-import`, `constant` and `calls`, across Apps, at most 6 steps, each part one time, stopping at a part with a page or a route; nearest first, then by label in byte order (a rule, not an example); a route keeps its method (`GET /faqs`); at most 5, then `+N more`; one item on each line of the card; approximate; no fact when no page is found. A static folder has no `shown at`. **The fact `shown at` in release A confirmed by the owner on 2026-12-23**; the rules of the walk proposed by the lead and confirmed by the owner on 2026-12-23 (the worker reports `shown at` on three real apps); the order, the method word and one item on each line **confirmed by the owner on 2026-12-23**. |
| D509 | **What the map did not look for** gets the four entries of 28a. Proposed by the lead. |
| D510 | **Two releases**: A = JavaScript and Ruby; B = Go, Rust and the source folder of a Wrangler file. PHP gets its static folder with the PHP reader (issue 9). Proposed by the lead. |
| D511 | **The page change is small**: no new shape, colour or legend entry; one helper for "a code part with the fact `files`", the words of two facts and of one line, no "Not known from the code" for a folder part, two groups of `files` in the box, `shown at` on lines, the folder in the line "Code", the changed files on the card; **under 2 500 bytes** (estimate: about 1 850; the first estimate of 550 bytes did not have the answers of the owner of 2026-12-23). **The limit of 2 500 bytes confirmed by the owner on 2026-12-23.** |
| D512 | **Two new words in the glossary**: "Content folder" and "Static folder". "Data store" stays for a place declared in configuration; the role `data` holds both. "Description" gets one sentence: a folder part has facts in its place. Proposed by the lead. |

# Open questions for the owner

None. The owner answered the last two on 2026-12-23:

1. **No line "serves" from the App to its own static folder**: the box
   inside the App says it (D501).
2. **The limits of the walk of `shown at`**: 6 steps, a stop at the first
   part with a page or a route, at most 5 items. They stay in release A;
   the worker reports `shown at` on three real apps (D508).

# Related

- [28a: the rule and the parts](/spec/28a-content-and-static-folders.md)
- [Handoff](/handoff.md), section 3
- [Decisions](/decisions.md)
- [Glossary](/glossary.md)
