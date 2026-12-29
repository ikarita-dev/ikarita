---
type: Spec
title: "ikarita spec 39a — two doors on the site: Guide and Docs, the first step"
description: "Built for 0.1.0-alpha.55, not published: the site gets a second door, Docs, with six groups in place of the nine pages of the reference. The pages and their addresses, where each section of today goes, what is cut, what comes from the code, how each old address leads to its new place, and what the tests check."
tags: [ikarita, spec, site, docs]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-29T22:50:42+09:00" }
---

The lead accepted this plan on 2026-12-29 (D1127 to D1129). It is built on `docs/two-doors` for `0.1.0-alpha.55`; nothing is published.

# The problem

The reference has nine pages with about 19 400 words. A person has one question, for example "why did
CI fail?" or "what does the map show for my Rails app?".

- **The answer is on several pages.** What the map has for Rails is in four sections of two pages: the
  table, the path of a request, Ruby, and the limits of Ruby.
- **One fact has several places.** The hooks have five, the skill has three, the CI job has four, and
  "how to keep the descriptions out of git" is two times on one page.
- **A text in two places becomes wrong in one.** Two sentences of the reference were wrong for this reason until `0.1.0-alpha.54`.
- **Rust and Go have no page and no section of their own.** Their facts are in the sections of other things.

The guide keeps its seven short pages. It answers the four questions with one example each. Docs says
each fact one time.

# The two doors

- The bar has `Guide` and `Docs`, side by side, in a window of more than 860 px. `The map`, `Share` and
  `GitHub` stay as they are.
- **In a narrow window** the bar has the name, `Menu` and `Install` (D1138). The menu has each link of
  the wide bar and `Examples`, in rows of 48 px, and marks the page of the reader. It opens over the
  page, so nothing moves. It is a `details` element, so it works with no script. With the script,
  Escape, a tap outside and a link close it.
- `/guide/` keeps its addresses and its menu of seven pages. Its second list, Reference, goes away.
  In its place is one line: `Every detail is in Docs`.
- `/docs/` is a page with the six groups and one line for each page. `/docs` goes there with `301`.
- The address of a page is `/docs/<page>`, with no group in it. So a page can change its group later
  and keep its address.
- The menu of Docs has the six groups with their pages. In a narrow window it is closed, as today.

# The pages

"From" names the page and the section of today.

## Set up

| Address | Title | From |
| --- | --- | --- |
| `/docs/install` | Install | `install-and-set-up`: Install, Binaries, Build from source |
| `/docs/first-map` | Your first map | `install-and-set-up`: Make the first map, Commit it, Open it. `agents-and-json`: The skill |
| `/docs/keep-it-current` | Keep it current | `keep-it-current`: At a commit, Check it, In CI (then one line with a link to the comment in a pull request), With your own folder of hooks |
| `/docs/agents` | Your agent | `agents-and-json`: When your agent installs, What the agent runs, Ask before a change, Ask after a change, What to tell your agent |
| `/docs/update-and-remove` | Update and remove | `install-and-set-up`: Update, Remove |

## The map

| Address | Title | From |
| --- | --- | --- |
| `/docs/boxes-and-lines` | Boxes and lines | `marks-and-words`: Boxes and lines, Go deeper, Read it without the browser |
| `/docs/cards-and-files` | Cards and files | `marks-and-words`: Read what a part does, Read a file in the map, What a table is |
| `/docs/descriptions` | Descriptions | `agents-and-json`: Ask for the missing descriptions, Descriptions are part of the work |
| `/docs/changes` | What changed | `marks-and-words`: Since your last look, Since a commit, Read the marks, Where and why |
| `/docs/impact` | Impact and addresses | `marks-and-words`: See what uses what, Addresses to check, Follow one address |
| `/docs/services-and-folders` | Services, jobs and folders | `marks-and-words`: Outside services, Addresses and pages, Content and static folders. `limits`: Services, Content and static folders |
| `/docs/how-it-works` | How it works | `how-it-works`: From the code to the map |

## Your stack

| Address | Title | From |
| --- | --- | --- |
| `/docs/frameworks` | What each framework has | `languages-and-frameworks`: the table, Follow a request, What the map reads. `limits`: what is true for all frameworks |
| `/docs/javascript` | TypeScript and JavaScript | the section of the language and of its limits, and The way of one address in Next.js |
| `/docs/ruby` | Ruby and Rails | the section of the language and of its limits, and the sentences on Rails in the table, the request and the addresses |
| `/docs/php` | PHP: Laravel, CakePHP and Symfony | the same for PHP, with Livewire |
| `/docs/python` | Python | the same for Python |
| `/docs/rust` | Rust | new page, only from sentences that exist: Axum, the tables of SQL text, the limits of Rust and of its reader |
| `/docs/go` | Go | new page, only from sentences that exist: the five routers, GORM, templ, `go list`, the limits of Go |

Each page of a language has the same three parts: what the map shows, what it does not show, and an
example of a public project when the page Examples has one. For Python and for a framework with no path
of a request, the first sentence says it.

## Commands and settings

| Address | Title | From |
| --- | --- | --- |
| `/docs/commands` | Commands | `commands`, complete |
| `/docs/settings` | Settings and files | the variables, `ikarita.toml`, the exit codes, and each file that ikarita writes, now on five pages |
| `/docs/json` | The map as JSON | `agents-and-json`: Give it data |

## Sharing and privacy

| Address | Title | From |
| --- | --- | --- |
| `/docs/shared-links` | Shared links | `shared-links`, without the last two sections |
| `/docs/pull-request-comment` | A comment in each pull request | `keep-it-current`: A comment in each pull request, with the link |
| `/docs/your-own-service` | Host your own service | `shared-links`: The share service, Host your own service |
| `/privacy` | Privacy | stays at its address; the menu links to it |

## When something is wrong

| Address | Title | From |
| --- | --- | --- |
| `/docs/problems` | Problems and repairs | `keep-it-current`: When CI says that the map is old, At a merge conflict, When a hook replaces a commit, and the file that ikarita cannot read. Each heading is the line that the person sees |
| `/docs/limits` | Limits | `limits`: What is not on the map, The page of the map, The program |

These are 27 pages (28 from `0.1.0-alpha.57`, with `/docs/not-on-the-map`), the first page of Docs, and the page Privacy. Each of the 27 except `commands` has at
most 900 words. The plan said at most 12 000 words together, without `commands`, in place of 17 045. **The
build does not reach this number:** the pages have about 16 200 words. The lead accepted it on 2026-12-29: no fact goes
away for a number. Rust, Go and Settings are new pages. A person reads one page of 100 to 900 words, not
one of up to 3 800.

# What is cut

A text is cut only when its fact stands in its one place, or when no reader of today needs it.

1. **`how-it-works`, "What each command does"** (375 words): each sentence is also in Commands, Shared
   links or Descriptions.
2. **The second text of the descriptions** (413 words): it says the same as the text above it. The three
   facts that only it has stay: the doc comments of each language, git that renames a file, and the hash.
3. **The start of the limits of Ruby, PHP and Python:** each repeats what the map shows. Only the lists stay.
4. **The hooks, the skill, the block in `AGENTS.md`, the CI job and the merge driver** have one place
   each. The other places link to it.
5. **The list of the seven readers in one paragraph** (`how-it-works`): the pages of the languages say it.
6. **Old versions:** what versions before `0.1.0-alpha.38` did with descriptions, the job file of
   `0.1.0-alpha.8`, and the links of `0.1.0-alpha.18` to `0.1.0-alpha.26`. The first two move to one line in Problems. The
   third one stays in Shared links until its last link can have stopped (90 days), because it is about privacy.
7. **Measured sizes** (`51 %`, `39 %`, `66 %`, the budgets of the Rust reader): the specs have them. The page
   says what the person sees, and that `Ctrl` or `Cmd` and the wheel make it larger.

No limit is cut. The change says in its commit where each limit went.

# What comes from the code

| Text | Today | In this step |
| --- | --- | --- |
| The help of each command | a copy by hand, and a test compares it | `cargo xtask docs --write` puts it in the page, as `readme --write` does; the test stays |
| The list "What is not on the map" | a copy by hand, and a test compares it | the build of the site writes it from `GENERAL` (`{{GENERAL_LIMITS}}`) |
| The number of services in the catalog (`82`) | written by hand, and wrong: the catalog has 85 | the build of the site counts them (`{{SERVICES}}`) |

The table of the frameworks moves as it is. The second step (I46) is one table in `crates/core`, and a
test that runs the example repository of each framework: for each "yes" the map must have the fact, and
for each "not yet" it must not.

The interactive page does not change, so its limit of 224 000 bytes has no part in this.

# The old addresses

A browser keeps the part after `#` when the service sends it to another address. So:

- **A page with one new place** gets a `301`: `commands`, `how-it-works`, and `shared-links`. The names of
  the sections stay the same there. `how-it-works#commands`, `shared-links#service` and
  `shared-links#host` have an anchor with one link to the new place.
- **A page that is now several pages** stays at its address as a list with one link for each old section,
  as `read-the-map` does (`MOVED` in `xtask/src/site/guide.rs`): `install-and-set-up`, `marks-and-words`,
  `languages-and-frameworks`, `keep-it-current`, `agents-and-json`, `limits`. A small script opens the new
  place at once when the address names a section. Without JavaScript the person clicks one time.
- The pages with a `301` are in `MOVED` of `share-service/src/site.rs`.
- `read-the-map` gets the new places, so that nobody goes through two lists.

These pages are not in a menu and not in the sitemap. The README, the CHANGELOG, `llms.txt`, the home
page, the foot and the page Privacy link to the new addresses directly.

# What the tests check

1. Each address of `/guide/` of `0.1.0-alpha.54`, with each `id` that it had, leads to a page that exists and
   to an `id` that exists on it. The list of the old addresses is a file of the
   tests (`tests/browser/support/old-addresses.json`).
2. No page of the site links to an old address.
3. Each page of Docs is in one group, in the menu, on `/docs/` and in the sitemap, one time.
4. The help, the list of `GENERAL` and the number of services are equal to the code.
5. Each variable that the program and `install.sh` read is on Settings, and no other.
6. Each page of Docs has at most 900 words, except Commands.
7. The checks of each page of the site stay: no error, no request to another origin, the contrast, 360 to
   1440 px with no sideways scroll, the keyboard, and no JavaScript (14e).
8. `check-service.sh` asks for each page of `/docs/` and one old address after a release.

One fact in one place cannot be tested by a program. The person who reviews reads the list of cuts.

# The order of the work

Each step is one commit, and all are in one release: half of the Docs would be worse than the reference.

1. The routes, the menu, the page `/docs/`, and the test of the old addresses.
2. The six groups, one commit for each.
3. What comes from the code.
4. The old addresses, `llms.txt`, the README and the home page.

# Not in this step

- A search. The pictures of the site were made again with `tests/browser/pictures/make.js`, and Boxes and lines has a
  new one, `shapes.webp`, from the same script.
- A repair of the text of `GENERAL` about tables, because it changes each committed map.
- A translation.
