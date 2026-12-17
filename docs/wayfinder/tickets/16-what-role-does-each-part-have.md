---
type: Ticket
title: "What role does each part have?"
description: "Can five roles, the same in each language, replace the fixed kinds of the core and the page, so that a new language needs a new reader and no new map? A design for 0.1.0-alpha.5, with a paper test on TypeScript, JavaScript, Rails, Laravel and Python."
x-wayfinder-type: grilling
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["06", "13"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-17T12:42:22+09:00" }
verified: { by: "human:adusingi", at: "2026-12-17T12:42:22+09:00" }
---

## Question

Can five roles, the same in each language, replace the fixed kinds of the
core and the page? Then a new language needs a new reader and no new map.

Decide the rule for what the map shows, the definition of each role, how
the map data and the page change, how two languages connect, and two
technical choices: the parser of the new readers, and what a box inside a
website is.

## Notes

Recorded 2026-12-17, at the start of the design of 0.1.0-alpha.5.

- **Why now.** v0 reads Rust, Go and Wrangler files (D17, D74). The brief
  also names HTML, JavaScript and CSS as a target, but v0 moved them to
  "after v0" ([after v0](/spec/17-after-v0.md)). A repository with only
  TypeScript gives an empty map today.
- **The real problem.** The reader boundary is good: a reader gives facts,
  the core draws (D76). But the core and the page know each kind by its
  name. The model has a closed list of nine kinds (02a); the page has a
  shape, a word and a tree icon for each of them, and a list of the kinds
  that are data stores. Each new language changes the core and the page
  again.
- **The doors of v0.** "Part" and "kind" are neutral words (D32), the map
  data holds machine values only, and each new kind is "format + 1"
  ([after v0](/spec/17-after-v0.md)). So the change is planned, but not
  its shape.
- **The text before "Answer" is the proposal of the lead.** The owner
  answered it on 2026-12-17: the section "Answer" is the decision, and it
  wins where the two differ. The pictures of three private projects of the owner are
  outside the repository; this file holds only generic examples.

## Proposal

### The rule

**The map shows each part that runs the app. It leaves out what only helps
to build or check it:** tests, docs, test data, examples, benchmarks, build
scripts and one-off scripts. This is D35 for each language.

A reader decides "runs the app" from facts that it can read with no build
and no network (D57, D59): a manifest, a configuration file of a known
framework, an entry file, or a configuration that serves or deploys the
code. When a reader cannot decide, the part is on the map. A missing part
is worse than one part too many.

### The five roles

| Role | Machine value | What it is | Examples |
| --- | --- | --- | --- |
| 1 App | `app` | A unit that runs or is built: it has its own manifest or entry. | crate, Go module, npm package, website, Worker, Rails app, Laravel app, Django project |
| 2 Inside an app | `inside` | A unit of code inside an app: a module, a package, a folder or a file of code. | Rust module, Go package, TypeScript file or folder, Rails model folder, Django app |
| 3 Data | `data` | A place that keeps data. | D1, R2, KV, queue, PostgreSQL, Redis, an S3 bucket, an analytics dataset |
| 4 Outside service | `outside` | A service of another owner that the code calls. | Stripe, Twilio, an e-mail API, an AI provider, a sign-in provider |
| 5 Job | `job` | Code that runs on a time or on a message, not on a request. | a cron trigger, a queue consumer, a Celery task, a Laravel scheduled command |

- **In and out.** A third-party library is not a part; it is a tag (D35),
  or it makes an outside service (role 4) when it is the SDK of one. A
  link in a page (`href`) is not a use. An environment is a fact of a part,
  not a part.
- **A library is an App** with the output `library`, as a library crate is
  today. Its place on the map does not change.
- **Level 1** holds the parts of roles 1, 3, 4 and 5. Role 2 is always
  inside an App (D31 for each language).

### What a reader gives, and what the core and the page know

A reader gives three values for each part: the **role** (closed list of
five), the **kind** (its own machine value, for example `crate` or
`npm-package`) and the **word** of its language (for example `crate`,
`Vite website`, `Go package`). The core sorts, joins and checks by role
and stable name only. The page draws a shape and a sign for each role,
and writes the word as the reader gives it. A new reader adds kinds and
words, never a shape, a colour or a rule of the page.

### Connections between languages: one method, a shared name

Each connection is the join of D78: one reader puts a shared name on its
part, another reader gives a use of that name, and the core joins them
([the join](/spec/07e-core-join.md)). The types of shared name:

| Type | Part that carries it | Use that names it | Exact? |
| --- | --- | --- | --- |
| `binding` (v0) | a data store of a Wrangler file | a binding name in the code | yes |
| `served-folder` | a website: its folder, or its build output (`dist`, `out`) | Wrangler `assets.directory`, a Tauri `frontendDist`, a folder that Rust or Go code serves | yes from a configuration, no from code or a Dockerfile |
| `package` | a package of a workspace: its `name` | a dependency on that name, or an import of it | yes |
| `api-address` | an App that serves HTTP: its routes, its custom domain | a URL or a path in a string of the code (`fetch("/api/…")`, `https://host/api`) | no: it comes from text |

An exact connection is a solid line; a connection from text is a dashed
line (D48). The same rule finds the paths of the API of a server for the
website that it serves, because both are on the same origin.

### The languages that the map cannot read yet

The map gets a list `notRead`: each language that the tool found and no
reader reads, with the number of files, for example `Ruby: 12 files`. The
files in the skipped folders (03a) do not count. The page shows the list
under the map, the committed map on the page of level 1.

### How the map data and the page change

What stays: the tree of parts, `parent`, the relation "uses" with `exact`
and `found`, the entry points and pages as lists (D33), the views, the
places of the boxes, the stable names of today, the committed map files.

| Change | Where |
| --- | --- |
| `format` goes from 1 to 2 ([the map data](/spec/02c-map-data.md)). | 02c |
| A new field `role` on each part, after `kind`. | 02a, 02c, 03a |
| A new field `word` on each part: the word of its language. The page no longer has a table of words for kinds. | 02a, 02c, 03a, 12b, 12e |
| `kind` becomes an open list: each reader declares its kinds. A new reader adds kinds with no change of the model. | 02a, 03a, 03b |
| The stable name of a new kind is `<kind>:<path>`; the nine names of v0 stay as they are, so today's maps keep their names. | 02d |
| New outputs: `website` and `library` for a package, `worker` for a TypeScript Worker. | 02a |
| New values of `Found.fact`: `package-dependency`, `import`, `served-folder`, `api-address`. | 02b, 07e |
| A new list `notRead` in the map. | 02b, 02c, 07a |
| The page: five shapes and five signs, one for each role, and the word from the data. The tree icons and the legend follow the role. | 12b, 12d, 12e |
| The rule "the data stores are in the last rows" becomes "roles 3, 4 and 5 are in the last rows". | 08a, 09b, 12d |

Today's Rust, Go and Wrangler maps must give the same map data, plus
`role`, `word` and `notRead`, and the same pictures.

Decisions that change or get a sharper meaning: D17 (the languages), D31
(level 1), D32 (the words: part, kind, and now role), D33 (the parts),
D35 (what is not a part, for each language), D36 (outputs), D74 (the
readers), D78 (the types of shared name), D106 (the patterns). Spec files:
02a to 02d, 03a to 03g, 06a, 07a, 07e, 08a, 09a, 09b, 12b, 12d, 12e, 17.

## Paper test

For each stack: what each role holds, and the shared name that connects it.

### TypeScript and JavaScript

| Stack | App | Inside | Data | Outside | Job | Connection |
| --- | --- | --- | --- | --- | --- | --- |
| Vite and React | the package with `vite.config.*`; word `Vite website` | the folders and files of `src/` | none, or a store of an SDK | from SDK packages and URLs | none | its `dist` served by a server (`served-folder`); `fetch("/api/…")` and `server.proxy` (`api-address`) |
| Next.js | the package with `next`; word `Next.js app` | `app/` or `pages/`, `components/`, `lib/`, root files such as `middleware.ts` | Prisma or Drizzle configuration, a database driver | SDK packages, URLs | `vercel.json` crons; timers in `instrumentation.ts` (see the choices) | `page.tsx` are pages, `route.ts` are REST entry points; `output: "export"` gives a folder that a server serves |
| Express | the package with `express` and a start file | files and folders | `pg`, `mongoose`, `prisma/schema.prisma` | SDK packages | `node-cron`, a BullMQ worker | `app.get(…)` are REST entry points; a static folder (`express.static`) |
| Astro | the package with `astro.config.*` | `src/components`, `src/layouts`, `src/lib` | an adapter binding (Cloudflare) | SDK packages | none | `src/pages/*` are pages; the Cloudflare adapter joins the Wrangler reader |
| Plain HTML and JavaScript, no `package.json` | a folder with `index.html` outside the skipped folders; word `static website` | the scripts that the pages load, and their imports | none | URLs | none | the folder is served by Wrangler, Tauri, Rust or Go (`served-folder`) |
| npm or pnpm workspaces | each package of `workspaces` or `pnpm-workspace.yaml` that runs or is built; a root with only scripts is not an App | as above | as above | as above | as above | a dependency on a workspace package (`package`), as a Cargo dependency |

### Rails, Laravel and Python

| Stack | App | Inside | Data | Outside | Job | Connection |
| --- | --- | --- | --- | --- | --- | --- |
| Rails | the folder with `config/application.rb` | the folders of `app/` (models, controllers, views as pages) and `lib/`, by namespace | `config/database.yml`, `config/storage.yml`, Redis | gems that are the SDK of a service | `app/jobs`, Sidekiq or Solid Queue, `config/recurring.yml` | `config/routes.rb` are entry points; JavaScript of `app/javascript` by package name |
| Laravel | `composer.json` with `laravel/framework` | the PSR-4 folders of `app/` (Http, Models, Services) | `config/database.php`, `config/queue.php`, `.env.example` | Composer packages of a service | `app/Jobs`, the schedule in `routes/console.php` | `routes/web.php`, `routes/api.php`; the Vite build in `public/build` (`served-folder`) |
| Django | the project with `manage.py` and its settings | each Django app (a folder with `apps.py`) and its modules | `DATABASES` in the settings, the Celery broker | packages of a service | Celery tasks, Celery beat, management commands | `urls.py` are entry points; templates are pages |
| FastAPI | the package with `FastAPI()` | Python packages and modules | an SQLAlchemy URL | `httpx` calls, packages | background tasks, a scheduler | the routes are entry points |

**Result.** Each stack fits the five roles with no sixth role. The work is
in the readers and their patterns (D79), not in the core or the page.

### Three real projects (private pictures)

The lead drew the new map of three private projects of the owner by hand:
a Rust app with a Vite website served by a Worker, a TypeScript-only
Next.js app, and a Go server that serves a Next.js static export. The
pictures are outside the repository. Findings:

- The Rust app gets three new kinds of box: the website, an analytics
  dataset and nine outside services. Today its Worker has no line to its
  D1 database, because the binding name is in a `const`.
- The TypeScript app gives an empty map today. With roles it has four
  Apps, one Data, seven Outside and three Jobs.
- In the Go app, the website is served only because of a `Dockerfile` and
  an environment variable. That connection can only be dashed.

## Weak cases

1. **"App" for a library.** A shared library is not an app. The word of
   the role is wrong there; the output `library` corrects it.
2. **A timer inside a running app** (a `setInterval` at start-up, a Go
   ticker). It is a job, but it has no unit of its own.
3. **A large flat folder.** One real `lib/` has 83 files. A box for each
   file gives 83 boxes in one level.
4. **A served folder that only a `Dockerfile` or a variable names.** No
   reader reads them; the connection is approximate or missing.
5. **A tool that runs once** (a migration crate in `scripts/`). The reader
   cannot know that it runs once, so it stays on the map.
6. **URLs that are not calls.** A payment link or a meeting link in a page
   is text, not a use. Only an HTTP call counts, and only a known host
   makes an outside service.
7. **Another app of the same owner** called by its address is an outside
   service, because one map covers one repository (D11).
8. **Autoload with no import line** (Rails, Laravel facades). The
   relations inside come from names, so they are approximate.
9. **Configuration in code** (Django settings, a `DATABASE_URL`). Data
   comes from a driver package and a migration folder, not from a value.
10. **The list `notRead` counts build scripts too** (Shell, a packaging
    formula). It is honest, but it can look like a gap of the map.

## Technical choices (proposals for the owner)

### The parser of the new readers

| | tree-sitter | oxc |
| --- | --- | --- |
| In ikarita today | yes: the Go reader uses `tree-sitter` 0.26.13 and `tree-sitter-go` 0.25.0 | no |
| Rust version | `tree-sitter` 0.26.x needs 1.77; 0.27 needs 1.90 | `oxc_parser` 0.163.0 needs 1.98.0; the last version for 1.89 is 0.102.0 (2025-12-08); the minimum goes up about each six weeks |
| Languages | grammars on crates.io for TypeScript and TSX (0.23.2), JavaScript (0.25.0), Python (0.25.0), Ruby (0.23.1), PHP (0.25.2); each depends only on `tree-sitter-language` 0.1, so it works with 0.26 | JavaScript and TypeScript only |
| Licence | MIT | MIT |
| Cost | C code and a C compiler, already accepted for Go | pure Rust, faster, full TypeScript |

ikarita supports Rust 1.89 (`rust-version` in `Cargo.toml`).

**Proposal: tree-sitter.** One engine for each later language, the same
parse child (D163) and the same limits, with no raise of the Rust version.
The readers need imports, exports and a few patterns, not types, so the
speed and the depth of oxc are not needed. Keep `tree-sitter` at 0.26
until ikarita raises its Rust version to 1.90.

### What is a box inside a website

- **A:** the website is one box, with nothing inside.
- **B:** a box for each folder of code; a file counts on its folder.
- **C:** a box for each folder and each file of code, as the Rust reader
  does with modules: a file is a module, a folder is a part that holds its
  files, and its `index.ts` is the code of the folder.

In all three, CSS files count as files of their part, and HTML pages are
pages of their part (D33): neither is a box.

**Proposal: C.** It is the module of the language (an ES module is a
file), the same rule as Rust, and it shows the pages of a small website
that are single files. Its cost is a large flat folder (weak case 3); a
level with many boxes is a matter of the page, not of the model.

### A timer inside a running app

**Proposal:** a Job box only for a job that the configuration declares (a
cron trigger, a queue consumer, a worker process, a schedule file). A
timer inside a running app is an entry point of the type `job` on the
part that holds its code, like a route. The pictures show both.

### Many outside services

**Proposal:** one box for each service, from a fixed list of SDK packages
(exact) and of hosts in a call (approximate), as the tags of D35 come from
a fixed list. An unknown host gives no box; the map names it in "what the
map did not look for".

## Open questions for the owner

1. Is the rule "the map shows what runs the app" right, also when it keeps
   a tool that runs once?
2. Are the five roles right, and is "App" the right word also for a
   library?
3. What is a box inside a website: A, B or C? Choose from the pictures.
4. A timer inside an app: a Job box, or an item on the list of its part?
5. Many outside services: a box for each, or one box that opens?
6. Is tree-sitter the parser, with Rust 1.89 kept?
7. Is the order right: alpha.5 TypeScript and JavaScript, alpha.6 the
   folder map, alpha.7 outside services, databases and jobs? Outside
   services and jobs are in the pictures already; they could move to
   alpha.5 for the readers that find them easily.
8. Is the list `notRead` shown on the map itself, or only in the card of
   level 1 and in the guide (as D186 did for "what the map did not look
   for")?

## Answer

Resolved 2026-12-17. The owner decided, after a look at pictures of three
projects and at a prototype with two forms of the first picture.

**The map shows what runs the app, with five roles that are the same in
each language.**

| Question | Decision | Row |
| --- | --- | --- |
| 1 | Yes to the rule. Tests, docs, build scripts and one-time helpers are not boxes; one quiet line names them. | D203 |
| 2 | Yes to the five roles, and to "App" also for a library. | D204 |
| 3 | C: each folder and each code file is a box. | D205 |
| 4 | A Job box only when the configuration declares the job. A timer in the code is on the card of its part. | D206 |
| 5 | One box for each outside service. | D207 |
| 6 | Yes: tree-sitter, and Rust 1.89 stays supported. | D208 |
| 7 | Small releases. The lead proposes the split in four releases, alpha.5 to alpha.8; the owner has not confirmed the split. | D213 |
| 8 | On the card of the first picture and in the guide, not as boxes. | D209 |

The owner also decided the form of the page:

- A folder is closed at the start, and a click opens a box with content.
  The boxes of the path are at the top, the title is the real path, the
  word "level" is never shown, and the map fills almost the whole window
  (D210).
- `N inside ›` is green in ink, and has the strong accent in paper (D211).
- The lines are Bezier curves, and no line passes behind a box (D212).

**What differs from the proposal:**

- A tool that runs once is not a box. The proposal kept it on the map
  (weak case 5).
- The list `notRead` is not under the map. It is on the card of the first
  picture and in the guide.
- Jobs and outside services come after alpha.5.

**For the spec, not decided here:** how a reader knows a one-time helper
with no setup. One possible sign is a package that only tests and scripts
use.

## Blocked by

- [What is a part on the map?](/wayfinder/tickets/06-what-is-a-part-on-the-map.md)
- [How does a contributor add a language?](/wayfinder/tickets/13-how-does-a-contributor-add-a-language.md)

## Related

- [What is a part on the map?](/wayfinder/tickets/06-what-is-a-part-on-the-map.md)
- [How does a contributor add a language?](/wayfinder/tickets/13-how-does-a-contributor-add-a-language.md)
- [The parts](/spec/02a-parts.md)
- [The map data](/spec/02c-map-data.md)
- [The reader boundary](/spec/03a-reader-boundary.md)
- [The core: the join](/spec/07e-core-join.md)
- [After v0](/spec/17-after-v0.md)
- [Decisions](/decisions.md)
- [Wayfinder map](/wayfinder/map.md)
