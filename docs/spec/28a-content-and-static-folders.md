---
type: Spec
title: "ikarita spec 28a — content folders and static folders: the rule, the parts, the lines, the route where the content is shown, and the stacks"
description: "How the map shows the pieces of an app that are not code: a folder of content that the code reads (lessons, articles, data files) as a data part on level 1, and the static folder that a website serves (fonts, pictures, text files) as a part inside its App. One box for each folder, with facts in place of a description, a line from the parts that read it, and the fact `shown at`: the pages and routes that show the content. The stacks of the first release and of the second release. The owner accepted the design on 2026-12-23; release A (JavaScript and Ruby) is built."
tags: [ikarita, spec, content, static, map-every-piece]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-25T10:28:00+09:00" }
---

This file is the first of two files on the pieces of an app that are not
code. The owner accepted the design on 2026-12-23. The rows D500 to
D512, and D541 to D546 of the build, are in [decisions](/decisions.md).

| File | What it specifies |
| --- | --- |
| `28a` (this file) | The rule, the two kinds of folder, the parts, the facts, `shown at`, the lines, the files, the stacks, what the map did not look for |
| [28b](/spec/28b-content-and-static-work.md) | What the model, the core and the page need, the examples, the tests, the size, the order of work, the decisions, the open questions |

# The problem

A map that shows only code does not show the whole app. An example: a
Next.js app with a `content/` folder of about 100 MDX and Markdown
lessons. `lib/content.ts` reads the folder with
`path.join(process.cwd(), "content")`, and the website shows the lessons
at `/learn/…`. The same app has a `public/` folder with fonts, pictures
and text files, and the website serves them as they are.

Today the map shows neither folder and no line to them. The files of
`public/` are files of the App (19b, "Files that are not code"), and its
HTML files are pages of the App (D333). A person who reads the map does
not see what the users read, which part reads it, and where the website
shows it. This fails question 2 (what does each part do?) and question 4
(what does each part impact?) of the [brief](/brief.md). The owner: "the
map shows how the code fits together and how data moves through it".

# The rule

**The map shows each piece that makes the running app, not only its
code** (the owner, 2026-12-20). It leaves out what does not run in the
app and what a person does not need to understand it.

| On the map | Not on the map |
| --- | --- |
| The code, as today | Tests, fixtures, examples, benchmarks (19b, 27b) |
| **A content folder**: a folder that kept code of the app reads | Developer scripts, seeds, migrations |
| **A static folder**: a folder that a website serves as it is | Built output (`dist`, `build`, `out`, `tmp`, `log`) |
| **`docs/` when kept code reads it while the app runs** (a documentation website): a content folder | Third-party code (`node_modules/`, `vendor/`) |
| | **`docs/` in all other cases** (the owner, 2026-12-23; D203, D238) |

**One box for each folder, never one box for each file.** A folder of
100 lessons is one box with a summary of its files.

# The two kinds of folder

| | Content folder | Static folder |
| --- | --- | --- |
| What it is | Files that the code reads while the app runs: lessons, articles, data files, texts of e-mails | Files that a website sends to the browser as they are: fonts, pictures, icons, `robots.txt`, `llms.txt`, HTML pages |
| Where the box is | On level 1, with the data parts: several Apps can read one folder | Inside the App that serves it: it belongs to one website |
| How the reader finds it | A path in the code ("How a reader finds a content folder") | The folder of a framework ("How a reader finds a static folder") |
| Line | From each part that reads it: **reads**, approximate (dashed) | None from its App: the App contains it. A line **reads** from a part that reads it |

**A folder that is a static folder and that the code also reads is one
box**: the static folder, inside its App. The line "reads" goes to it
from the part that reads it, also from another App (the line then goes
into the App).

**The word of a line to a static folder names the folder** (the owner,
2026-12-23). On level 1 a line from another App goes to the App that
contains the static folder, so it looks like a use of the whole App. Its
word is "reads" and the label of the folder: "reads `public`". The item
of `found` of the relation `reads-folder` has `name` = the label of the
folder, as "serves `web/dist`" of 19d, and the page writes that word also
when the relation comes from a part inside the line.

# The parts

| Field | Content folder | Static folder |
| --- | --- | --- |
| kind | `content-folder` | `static-folder` |
| role | `data` | `inside` |
| word | `content folder` | `static folder` |
| stable name | `content-folder:<path>` | `static-folder:<path>` |
| label | the path from the root of the repository (`content`, `apps/web/content`) | the name of the folder (`public`), as each folder part inside an App (19b) |
| parent | none (level 1, as each data part) | the App |
| `code` | its first file in byte order, line null | the same |
| facts | `files`, `folders`, `shown-at` | `files`, `folders`, `served-at` |
| description | none: the facts take its place (D52) | the same |
| `files` | the files of the folder that no code part owns ("The files") | the same |

- **The path of a stable name is from the root of the repository** (02d),
  for both kinds: `static-folder:apps/web/public`.
- **The label.** A content folder is on level 1, away from its App, so
  its label is its full path, as the label of a data store names it in
  full. A static folder is in its App, so its label is the name of the
  folder, as the label of `js-folder` (19b) and of the folders of a Rails
  app (27b).
- **The code** in the map data is a file, not the folder, so the place
  in the tree works as for each folder part (19b: the code of a folder
  is a file in it). The first file is the first file directly in the
  folder, else the first at any depth, in byte order.
- **The line "Code" of the card shows the folder** (the owner,
  2026-12-23): its path with `/` at the end (`content/`), with a link to
  the folder on the host (the form `tree/<commit>/<path>` in place of
  `blob/…`). With no link base (a map that is not committed), the path is
  plain text. The page takes the path from the stable name.
- **The kinds are in the model**, shared by the readers, as `StoreKind`
  is. A static folder comes from the reader of its App. When a website
  is in the folder of a Rails app, two readers give one `public`: the App
  on level 1 keeps it (D544). A content folder comes from the core only:
  a reader gives the path that the code reads (`reads`, 03a), because one
  reader does not know the code parts of the others (D541).
- **A folder with no file that counts** (empty, or only hidden files) is
  no part and gives no line. A static folder that holds only code parts
  stays a part, with `files` = `0` (D544).

## A static folder takes the place of the folder part of its path

Today the JavaScript reader gives `js-folder:public` when `public/`
holds a kept code file (a script that an `index.html` loads, 19b). From
this release the static folder takes the place of that folder part: the
code parts in it are inside the static folder part, and there is no
`js-folder:public`. So one folder gives one box. The box shows its facts
and "N inside", and it opens as each folder part.

## The description

A folder has no doc comment, so it has no description (D52). Its facts
take the place of the description. A data part already works this way.
A static folder is the first part of the role `inside` that does: so
`ikarita check`, the count "N of M parts have no description", the
template of descriptions (23a) and the box "no description yet"
must leave it out. **A folder part counts in neither number of "N of M
parts have no description"** (the owner, 2026-12-23): not in N, and not
in M. A content folder is a data part, so it is already out of both. **One rule decides it, in the model:** a code part
needs a description unless it has the fact `files`. The core, the CLI and
the page use this rule; none of them reads the kind (D204). See 28b,
needs 2, 11, 12 and 13 to 16.

## The facts of a folder

The box shows the first fact; the card shows all of them, in this order.
**The box shows at most 2 groups of `files`**, then the rest as `other`;
the card shows the whole value (at most 3 groups, then `other`). The
owner confirmed both forms on 2026-12-23.

| Fact | Of | Value | Example |
| --- | --- | --- | --- |
| `files` | both | The number of files of the part for each extension, the most frequent first (equal numbers in byte order of the extension), at most 3, then the rest as `other`. A file with no extension counts under its name. It counts each file of the part, also a template of an engine, so the count agrees with the disk (D717). | Card: `92 .mdx, 15 .md` · `12 .svg, 3 .woff2, 1 .ico, 3 other`. Box: `92 .mdx, 15 .md` · `12 .svg, 3 .woff2, 4 other` |
| `folders` | both | The names of the folders directly in it, in byte order, at most 5, then `…`. No fact when there is none. | `lessons, glossary` |
| `shown-at` | content folder | The pages and routes that show the content ("Where the content is shown"). The card shows one item on each line. | `/learn, /learn/[slug], GET /api/search` |
| `served-at` | static folder | The path where the website serves it | `/` |

- The count leaves out hidden files (a name that starts with `.`), the
  files of a left-out folder inside it (19b, 27b) and the files of the
  code parts inside it. A code file that its App leaves out, for example a
  minified file, counts in the quiet line of the App (19b), not here.
- An HTML page in a static folder counts as a file of `.html`, and it
  stays a page (D333) of the deepest part that contains it (19b): now the
  static folder, not the App. Its label does not change.

# Where the content is shown (`shown at`)

The fact `shown-at` of a content folder lists the pages and the routes
that send its content to the users. **The core computes it from the
relations of the map. No reader parses more code for it.**

**The walk.** The walk starts at each part that has a line "reads" to
the folder. From a part P it goes to each part that uses P (the relation
"used by"), and from there again.

1. **The relations.** The walk follows the relations between two code
   parts: `import`, `use-line`, `path`, `go-import`, `constant`, `class-name` and
   `calls` (a page that calls a route of its own site, 22c: the route
   reads the content and the page shows it). It does not follow
   `package-dependency`, `cargo-dependency`, `served-folder`, `binding`,
   `package` and `runs`: they join manifests, data stores, services and
   jobs, not the flow of the content.
2. **Across Apps: yes.** An import of a package goes to the file of the
   package (19c). When a relation goes to the App itself (rule 4 of 19c),
   the walk treats it as a relation to each part of that App that it has
   reached. A `calls` that goes to the App itself does not count: no route
   of the App has that path, so it proves nothing. So a shared package that reads the folder leads to the pages
   of each website that uses the package.
3. **The result.** Each part that the walk reaches gives its **pages
   whose label starts with `/`** and its **entry points of the interface
   `rest`** (22c; the Rails routes of 27e). A page whose label does not
   start with `/` is a file, not a route (a Rails view
   `orders/show.html.erb`, an `index.html` outside a static folder): the
   route of its controller already says it.
4. **The walk stops** at a part that gives a page or a route: its users
   do not show the content through it. It also stops after **6 steps**
   from a part that reads the folder. Each part is visited one time, so a
   cycle ends.
5. **The order is a rule** (the owner, 2026-12-23): by the number of
   steps (the nearest first), then by label in byte order. Two equal
   labels are one item. **At most 5 items**, then `+N more`.
6. **The label of an item** is the label of the page or the entry point
   as the map has it: a route keeps its method (`GET /api/search`, `GET
   /faqs`); a page has none (`/learn/[slug]`). The value joins the items
   with `, `; the card shows one item on each line.

- **No page found: no fact.** A content folder that only a job, a
  command or an e-mail reads shows no website; the fact would say
  nothing true. The walk is approximate, so "not shown" would claim too
  much. The entry of "What the map did not look for" says the limit.
- **Approximate.** The line "reads" and the lines `constant` and `calls`
  are approximate (dashed), so the fact is approximate. Its word on the
  card says it: "shown at (approximate)".
- **A shared file is correct.** A sitemap or a search route that reads
  the lessons puts its route in the list: it also sends the content.
- **Rails works in release A.** A model reads the folder
  (`Rails.root.join("content", "faq.yml")`); the controller names the
  model, so the relation `constant` (27c) goes from the controller to
  the model; the controller file owns the routes of `config/routes.rb`
  (27e, release B of Ruby, published in `0.1.0-alpha.14`). The walk goes
  from the model to the controller and lists `GET /faqs`. A route whose
  controller is not on the map gives nothing, as today.
- **A static folder gets no `shown-at`.** Each file of it is a page of
  its own path under `served-at`: `public/logo.svg` is `/logo.svg`. The
  fact `served-at` already says where the website shows it. A page that
  links to a picture is in the content of a template, which the readers
  do not read.

# How a reader finds a static folder

## The first release

| Stack | Reader | Static folder |
| --- | --- | --- |
| `Next.js app`, `Astro website`, `Nuxt app`, `React Router app`, `Vite website`, `Vue app`, `Svelte app` | JavaScript | `public/` in the App folder (D333) |
| `SvelteKit app` | JavaScript | `static/` in the App folder (D333) |
| `Rails app` | Ruby | `public/` in the App folder |
| `Laravel app`, `Symfony app`, `CakePHP app`, `Slim app`, `PHP website` | PHP | built with the PHP reader: `public/`, `webroot/` or `web/`, by the table of [31b](/spec/31b-php-inside.md) (D561) |
| `Django project`, `Flask app`, `FastAPI app` | Python | built with the Python reader, by the table of [32b](/spec/32b-python-inside.md) (D617) |

- **No line from its App.** The App contains the static folder, and the
  map draws no line between a part and a part inside it (19d, step 3).
  The fact `served-at` says that the App serves it.
- **A Worker of another App** that serves the folder (19d, step 2.1)
  keeps its line "serves" to the static folder part.
- A configuration that moves the folder (`publicDir` of Vite,
  `kit.files.assets` of SvelteKit) is not read, as in D333. The entry of
  "What the map did not look for" names the limit.
- **Rails changes 27b.** Today `public` directly in a Rails app folder is
  left out as `built` (27b, "What is left out"). It becomes a static
  folder. The default error pages of Rails (27a) count as files.
- **The other App words** (`website`, `Angular app`, `Electron app`,
  `gem`, `Rack app`, `Ruby program`) have no static folder in this
  release. A plain `website` is itself a folder of static files: its
  files are already the App.

## The second release

Go and Rust have no folder name of a framework: the code names the folder
that it serves. The reader gives the path and the place where the code
serves it (`ServedFact` with `servedAt`, 03a), and the core makes the part
(D715), because one reader does not know the websites of the others.

| Stack | Sign in the code |
| --- | --- |
| Go, `net/http` | `http.Dir`, also a `Dir` of another package in a file server; `http.FileServerFS`, `http.FS`, `http.ServeFile`, `http.ServeFileFS`; `os.DirFS` in a file server |
| Go, Gin | `Static`, `StaticFile`, `StaticFS`, `File`; `static.LocalFile` and `static.EmbedFolder` of `gin-contrib/static` |
| Go, Echo | `Static`, `StaticFS`, `File`, `middleware.Static` |
| Go, Fiber | `Static`, `static.New` |
| Go, `//go:embed` | the folder of a variable that a file server gets, also through `fs.Sub`, a name, a function and another package |
| Rust | `ServeDir::new`, `ServeFile::new` (tower-http); `Files::new`, `NamedFile::open` (Actix); `FileServer::from`, `StaticFiles::from`, `NamedFile::open` (Rocket), with `relative!`; `warp::fs::dir`, `warp::fs::file` |
| Rust, in the program | `include_dir!`, `#[folder = "…"]` of rust-embed |
| Cloudflare Worker | `assets.directory`, `pages_build_output_dir` or `site.bucket` of a Wrangler file with `main` (19d) |
| PHP | — | built with release A of the PHP reader (above); its content folders with release C ([31f](/spec/31f-php-jobs-addresses.md), D583) |

### Where a path starts

| Path | Start (D713) |
| --- | --- |
| `include_str!`, `include_bytes!` | the folder of the source file |
| `//go:embed` | the folder of the Go file |
| `include_dir!`, `#[folder]` of rust-embed, `relative!`, each path with `env!("CARGO_MANIFEST_DIR")` | the folder of the crate |
| `assets.directory` | the folder of the Wrangler file |
| A path of a running program in Go: `os.ReadFile`, `http.Dir` | the folder of the module, the folder of the package, the root of the repository |
| A path of a running program in Rust: `std::fs`, `ServeDir` | the folder of the workspace, the folder of the crate, the root of the repository |

A path of a running program starts in the folder where a person or a
server starts the program, and the code does not say it. The reader tries
each folder of the row:

- **One place fits:** it is the folder.
- **Two different places fit:** no part and no line, but the entry
  `folders that the code names by a path that fits two places of the
  repository`, with its place (D714). The map does not guess.
- **No place fits:** a read gives nothing. A served folder can be the
  output of a build: the start that has the most folders of the path wins
  (`web/dist` when `web/` is there), and the core looks for the website
  that builds it (19d, step 2).

### Which App contains the folder

The core makes the part `static-folder:<path>` for each served folder
that is in the repository (D715):

- **In the App that serves it.** A library crate is an App too. With two
  Apps, the one with the deepest folder at or above the static folder,
  else the first by name. The other App has the line "serves".
- A part inside the App that holds the call (a Go package, a module, a
  file) has the line "serves", as the Worker of 19d. The App itself has
  none: the box is in it.
- **No second box for a website.** A folder that is an App, a folder in a
  static folder, a folder of a website beside the server, and `dist`,
  `build` or `out` of a website keep the rule of 19d: the line goes to
  the website or to its static folder.
- It takes the place of a folder part with no code of its own
  (`js-folder:public`), as in the first release.
- A folder with other code of the map in it is no static folder: the entry
  `folders that the code serves and that hold code of the map` names the
  call.
- **A served folder that is not in the repository** goes to the website
  that builds it. With no such website, the entry `folders that the code
  serves or holds and that are not in the repository` names the call
  (D716).

### `served at`

| Code | Value (D719) |
| --- | --- |
| `http.Handle("/static/", http.StripPrefix("/static/", files))`, `r.PathPrefix("/").Handler(files)` | `/static`, `/` |
| `http.Handle("/static/", files)` with no `StripPrefix` | the path of the folder in the file server: `/` for `http.Dir`, `/dist` for an embedded `dist` |
| `r.Static("/assets", "public")` of Gin, Echo and Fiber | `/assets` |
| `nest_service("/s", …)`, `route_service`, `mount`, `fallback_service`, `Files::new("/s", …)` | `/s`; `/` for a fallback; with the path of a `nest` or a `scope` around it in one expression |
| A Wrangler file | `/` |
| A path that is not a fixed text, a group of a router (`r.Group("/v1")`), `ServeFile` | no fact |

A server that serves one folder at two paths has both: `/, /static`.

**Not covered:** chi and gorilla/mux work through `net/http`; the static
folders of other Go libraries, and of Poem, Salvo, Tide and other Rust
libraries, are not read. The two entries with the names of the libraries
say it (D719).

# How a reader finds a content folder

The reader looks for a **path that is a fixed text** in a call that
reads files. It resolves the path to a file or a folder of the tree.

## The first release

| Reader | Calls | A path is |
| --- | --- | --- |
| JavaScript | `readFile`, `readFileSync`, `readdir`, `readdirSync`, `opendir`, `createReadStream`, `stat`, `existsSync` of `fs`, `node:fs`, `fs/promises`, `node:fs/promises`; `import.meta.glob(…)`; `glob(…)` of `astro/loaders` (key `base`) | a string; `path.join` or `path.resolve` of `process.cwd()`, `__dirname` or `import.meta.dirname` and strings |
| Ruby | `File.read`, `File.readlines`, `File.open`, `File.foreach`, `Dir.glob`, `Dir[…]`, `Dir.children`, `Dir.each_child`, `YAML.load_file`, `JSON.load_file` | a string; `Rails.root.join(…)` or `File.join(…)` of `Rails.root`, `__dir__` or `File.dirname(__FILE__)` and strings |
| Python | `open`, `os.listdir`, `os.walk`, `glob.glob`; `read_text`, `iterdir` and `glob` of a path; the readers of pandas and polars; `joblib.load`, `torch.load` ([32g](/spec/32g-python-jobs-addresses.md), D637) | a string; a path from `Path(__file__)`, `os.path.join(…)`, `settings.BASE_DIR` |
| PHP | the table of [31f](/spec/31f-php-jobs-addresses.md), "Content folders" | the same place |

- A path from `process.cwd()` or `Rails.root` starts at the App folder.
  A path from `__dirname`, `import.meta.dirname` or `__dir__` starts at
  the folder of the file. A plain string starts at the App folder.
- **The start is enough** (D542). `path.join(CONTENT, slug)` has the fixed
  start `CONTENT`, so its folder is known. The reader follows a template,
  `+` and a name with one value in the same file, at most 4 names, as an
  address (22a). When the fixed start is a folder of code, the folder can
  be below it: the read gives the entry of a path that is not a fixed
  text.
- A path of `import.meta.glob` with `/` starts at the App folder, with
  `./` or `../` at the folder of the file, as Vite does. An alias gives
  nothing.
- A glob (`content/**/*.mdx`) stops at its first piece with `*`, `?`,
  `[` or `{`: `content`.
- A path that leaves the repository gives nothing.
- A path that is not a fixed text, in a call of the list, gives the entry
  `content folders that the code names by a path that is not a fixed
  text`, with the place of the first one of the file, as the addresses of
  22a do. A path that is only a parameter of a function is such a path.
- **Astro** (D542): an import of `astro:content` goes to the file of the
  content collections (`src/content.config.*`, else
  `src/content/config.*`), because Astro makes that module from it. So the
  walk of `shown at` reaches the pages that show a collection.

## From the path to the folder

The **content folder of a path P** is the first folder, from the root of
the repository down to P, that holds no code part at any depth and is not
the folder of an App.

| Path P | Folders on the way | Result |
| --- | --- | --- |
| `content/lessons/intro.mdx` | `.` has code; `content` has none | `content-folder:content` |
| `src/data/terms.json`, `src/data/blog` | `src` has code; `src/data` has none | `content-folder:src/data` |
| `src/terms.json` | `src` has code; no folder after it | none: the file stays a file of its part |
| `docs/guide.md`, read by kept code | `docs` has no code | `content-folder:docs` (the owner, 2026-12-23) |
| `public/data/prices.json` in a Next.js app | `public` is the static folder | the static folder, with a line "reads" |

- **No part** when the folder is left out (tests, scripts, built output,
  third-party code, 19b and 27b). A read from a left-out file (a test, a
  script) is no read: it gives no part, so `docs/` that only a script
  reads stays off the map.
- **The line:** from the part that holds the call (the file) to the
  folder, the new fact `reads-folder`, approximate (dashed), word
  "reads". The reader parses the text of the code with no type check, as
  for `calls` (22c).
- **A folder that holds a template that a part shows** (a view of Rails or
  PHP, 31e) counts as a folder with code: `resources/data` of a Laravel app
  is the content folder, not `resources` with its views (D658).
- Two reads of the same folder by one file give one line.

## The second release

| Reader | Calls |
| --- | --- |
| Go | `os.ReadFile`, `os.ReadDir`, `os.Open`, `os.DirFS`; `ReadFile` and `ReadDir` of `io/ioutil`; `filepath.Glob`, `filepath.Walk`, `filepath.WalkDir`; `//go:embed` |
| Rust | `include_str!`, `include_bytes!`, `include_dir!`, `#[folder]` of rust-embed; `read_to_string`, `read`, `read_dir` and `File::open` of `std::fs`, `tokio::fs`, `async_std::fs` and `fs_err` |

- A path goes through `+`, `filepath.Join`, `path.Join` and `fmt.Sprintf`
  in Go, and through `Path::new`, `join`, `format!` and `concat!` in Rust,
  and through at most 4 names of the same file (D542).
- The Rust reader does not look inside macro calls. It reads only the
  path of the three macros above.
  So an `include_str!` in the body of `lazy_static!` gives nothing.
- **What an embedded folder is for** (D717): a file server gets it: a
  static folder. A template engine gets it (`template.ParseFS`): nothing.
  The code does not say it: a folder with an `index.html`, or with a
  `.css`, `.js`, `.mjs`, `.wasm`, `.woff`, `.woff2`, `.ttf` or `.ico`
  file, is a static folder; each other one is a content folder.
- **A script or a style that the code reads by its fixed path** (D844): only a
  browser reads it. So `include_bytes!("../assets/app.js")` makes the first
  folder from the root that holds no code a static folder (`assets/`, or
  `assets/static/` when `assets/` holds code), also with no
  file server in the code. A script beside the code has no folder.

**What is no content** (D717), in Go and Rust:

| Not content | Examples |
| --- | --- |
| Test code, `build.rs` and doc comments | `_test.go`, `#[cfg(test)]`, `#![doc = include_str!("../README.md")]` |
| Folders of tests, examples, scripts, migrations and seeds | `tests`, `testdata`, `examples`, `scripts`, `migrations`, `seeds` |
| Templates that an engine fills | `templates`, `views`; `.tmpl`, `.gohtml`, `.hbs`, `.tera`, `.jinja` |
| Queries of a database | `sql`, `queries`; `.sql` |
| What a build or the app writes | `dist`, `build`, `OUT_DIR`; `uploads`, `cache`, `tmp`, `logs` |

Translations are content: a person reads them in the app.

**`shown at`** follows the Go and Rust lines `go-import`, `use-line` and
`path` to a part with routes (net/http, chi, Gin, Echo, gorilla/mux, Axum,
`worker::Router`). It stops at 6 steps as before. The map has no routes of
Fiber, Actix, Rocket and Warp, so there it gives no fact. A route in the root file
of a crate (`main.rs`) belongs to the App, and the map draws no line from
an App to a module inside it: a folder that only such a module reads has
no `shown at`.

# The files

The folder part **owns the files in its folder** that no code part owns
(02b, "The files of a part"), **also the files `.md` and `.mdx`** (the
owner, 2026-12-23). Today the core never gives a Markdown file to a part
(D126; `NeverOwned` of `crates/core/src/files.rs`), so a changed lesson
changes nothing. In a folder part a Markdown file is content, not a
document of the project: the rule of D126 stays for each other part.
Hidden files stay never owned. So:

- A change of a lesson marks the content folder as changed (D126). Each
  part that reads it gets "may be affected" (the owner, 2026-12-23). The App no longer changes for it.
- A change of a font marks the static folder as changed. No part uses a
  static folder by a line, except a part that reads it, which gets "may
  be affected". The App shows a change inside it, as for each part
  inside it.
- **A change of the code that reads or serves a folder does not mark the
  folder** (the owner, 2026-12-23, D546): code that only reads cannot
  change it. So `content` has no "may be affected" when only
  `lib/content.ts` changed. The fact of the relation decides it
  (`reads-folder`, `served-folder`), not the kind of the part: a database
  keeps its mark (07c).
- The impact view of a content folder shows each part that reads it.
- **The card of a changed folder part lists its changed files** (the
  owner, 2026-12-23): "1 file changed: `content/lessons/lesson-07.mdx`",
  "3 files changed: …". Each file is new, changed or removed between the
  two points in time; the paths are in byte order, **at most 5**, then
  `+N more`. The core gives the list (28b, need 9b); the page cuts it.

# What the map did not look for

New entries (02b):

| Text | Place | Until |
| --- | --- | --- |
| `content folders that the code names by a path that is not a fixed text` | the first call of each file | always |
| `a static folder that a configuration of the framework moves` | none | always |
| `pages that show a content folder through more than 6 steps, or with no line of the map` | none | always |
| `folders that the code names by a path that fits two places of the repository` | the first call of each file | always (Go, Rust; D714) |
| `static folders that the code names by a path that is not a fixed text` | the first call of each file | always (Go, Rust; D718) |
| `folders that the code serves or holds and that are not in the repository` | the first call of each file | always (Go, Rust; D716) |
| `folders that the code serves and that hold code of the map` | the first call of each file | always (Go, Rust; D715) |
| `static folders of Go code in a library other than net/http, Gin, Echo and Fiber` | none | a Go module exists (D719) |
| `static folders of Rust code in a library other than tower-http, Actix, Rocket, Warp, rust-embed and include_dir` | none | a crate exists (D719) |

The general entry `static and content folders of Go and Rust code` of the
first release is gone: the second release reads both.

A repository with no static folder and no content folder gets only the
general entries, so the map still says what it did not look for, for
each stack (AGENTS.md).

# Related

- [28b: the work](/spec/28b-content-and-static-work.md)
- [The parts inside an App](/spec/19b-js-inside.md)
- [The imports](/spec/19c-js-imports.md)
- [The website that a Worker serves](/spec/19d-served-website.md)
- [Websites, APIs and pages](/spec/22c-website-api-pages.md)
- [The Ruby reader: inside](/spec/27b-ruby-inside.md)
- [The Ruby reader: relations](/spec/27c-ruby-relations.md)
- [The Ruby reader: routes and views](/spec/27e-ruby-rails-later.md)
- [The content of a part](/spec/02b-part-content.md)
