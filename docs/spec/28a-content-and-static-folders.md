---
type: Spec
title: "ikarita spec 28a — content folders and static folders: the rule, the parts, the lines and the stacks"
description: "How the map shows the pieces of an app that are not code: a folder of content that the code reads (lessons, articles, data files) and the static folder that a website serves (fonts, pictures, text files). One box for each folder, with facts in place of a description, and a line from the parts that read or serve it. The stacks of the first release and of the second release. A draft: the owner has not accepted it."
tags: [ikarita, spec, content, static, map-every-piece]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-23T10:52:58+09:00" }
---

This file is the first of two files on the pieces of an app that are not
code. It is a draft: the owner has not accepted it. The proposed rows
D500 to D510 are in [28b](/spec/28b-content-and-static-work.md),
"Proposed decisions".

| File | What it specifies |
| --- | --- |
| `28a` (this file) | The rule, the two kinds of folder, the parts, the facts, the lines, the files, the stacks, what the map did not look for |
| [28b](/spec/28b-content-and-static-work.md) | What the model, the core and the page need, the examples, the tests, the size, the order of work, the proposed decisions, the open questions |

# The problem

A map that shows only code does not show the whole app. An example: a
Next.js app with a `content/` folder of about 100 MDX and Markdown
lessons. `lib/content.ts` reads the folder with
`path.join(process.cwd(), "content")`, and the website shows the lessons
to its users. The same app has a `public/` folder with fonts, pictures
and text files, and the website serves them as they are.

Today the map shows neither folder and no line to them. The files of
`public/` are files of the App (19b, "Files that are not code"), and its
HTML files are pages of the App (D333). A person who reads the map does
not see what the users read, and does not see which part reads it. This
fails question 2 (what does each part do?) and question 4 (what does each
part impact?) of the [brief](/brief.md).

# The rule

**The map shows each piece that makes the running app, not only its
code** (the owner, 2026-12-20). It leaves out what does not run in the
app and what a person does not need to understand it.

| On the map | Not on the map |
| --- | --- |
| The code, as today | Tests, fixtures, examples, benchmarks (19b, 27b) |
| **A content folder**: a folder that the code of the app reads | Developer scripts, seeds, migrations |
| **A static folder**: a folder that a website serves as it is | Built output (`dist`, `build`, `out`, `tmp`, `log`) |
| | Third-party code (`node_modules/`, `vendor/`) |
| | `docs/` (the owner, 2026-12-23; D203, D238) |

**One box for each folder, never one box for each file.** A folder of
100 lessons is one box with a summary of its files.

# The two kinds of folder

| | Content folder | Static folder |
| --- | --- | --- |
| What it is | Files that the code reads while the app runs: lessons, articles, data files, texts of e-mails | Files that a website sends to the browser as they are: fonts, pictures, icons, `robots.txt`, `llms.txt`, HTML pages |
| How the reader finds it | A path to a folder or to a file in the code ("How a reader finds a content folder") | The folder of a framework, or the code that serves a folder ("How a reader finds a static folder") |
| Line | From each part that reads it: **reads**, approximate (dashed) | From the website that serves it: **serves**, exact (solid) |

A folder that is a static folder and that the code also reads is one box:
the static folder, with both lines.

# The parts

| Field | Content folder | Static folder |
| --- | --- | --- |
| kind | `content-folder` | `static-folder` |
| role | `data` | `data` |
| word | `content folder` | `static folder` |
| stable name | `content-folder:<path>` | `static-folder:<path>` |
| label | the path from the root of the repository | the same |
| parent | none (level 1, as each data part) | none |
| `code` | the folder, with no line | the folder, with no line |
| facts | "The facts of a folder" | the same, and `served-at` |
| `files` | the files of the folder that no code part owns ("The files") | the same |

- **The role is `data`** (D204): the folder keeps data that the app reads
  or sends. So the box has the shape of a data store, it is in the last
  rows of the first picture with the other data parts (D250), and the
  card shows its facts and the section "Used by". The description check
  of `ikarita check` counts only code parts (D52), so it never asks for a
  comment in a folder of pictures. See open question 1 for the other
  choice, the role `inside`.
- **The path is from the root of the repository**, as each path of a
  stable name (02d): `public`, `apps/web/public`, `content`. Two websites
  with a `public/` each give two parts with two labels.
- **The kind is shared by all readers**, as the kinds of the data stores
  that the Wrangler reader and the Rust reader share (`StoreKind`). When
  two readers give the same folder, the core keeps one part (28b, need
  4).
- **A folder with no file** that counts (only hidden files, or empty) is
  no part and gives no line.

## The facts of a folder

A folder has no doc comment, so it has no description (D52). Its facts
take the place of the description, as for a data store. The box shows
the first fact; the card shows all of them.

| Fact | Value | Example |
| --- | --- | --- |
| `files` | The number of files of the part for each extension, the most frequent first (equal numbers in byte order of the extension), at most 3, then the rest as `other`. A file with no extension counts under its name. | `92 .mdx, 15 .md` · `12 .svg, 3 .woff2, 4 other` |
| `folders` | The names of the folders directly in it, in byte order, at most 5, then `…` | `lessons, glossary` |
| `served-at` | Only a static folder: the path where the website serves it | `/` |

- The count leaves out hidden files (a name that starts with `.`) and
  the files of a left-out folder inside it (19b, 27b).
- An HTML page in a static folder counts as a file of `.html`, and it
  stays a page of its App (D333). The box does not repeat the pages.
- The map does not say where the website shows a content folder (for
  example the route `/learn/…`). The reader would have to follow the
  code from the read to a route; that is out of scope (28b, "Out of
  scope").

# How a reader finds a static folder

## The first release

| Stack | Reader | Static folder |
| --- | --- | --- |
| `Next.js app`, `Astro website`, `Nuxt app`, `React Router app`, `Vite website`, `Vue app`, `Svelte app` | JavaScript | `public/` in the App folder (D333) |
| `SvelteKit app` | JavaScript | `static/` in the App folder (D333) |
| `Rails app` | Ruby | `public/` in the App folder |

- **The line:** from the App to the static folder, the fact
  `served-folder` (exact, word "serves"). The framework always serves
  this folder, so the fact has no doubt (D48).
- A configuration that moves the folder (`publicDir` of Vite,
  `kit.files.assets` of SvelteKit) is not read, as in D333. Then the map
  shows `public/` when it exists, and the entry of "What the map did not
  look for" names the limit.
- **Rails changes 27b.** Today `public` directly in a Rails app folder is
  left out as `built` (27b, "What is left out"). It becomes a static
  folder. The default error pages of Rails (`public/404.html`,
  `public/500.html`, 27a) stay as today: no page; they count as files.
- **The other App words** (`website`, `Angular app`, `Electron app`,
  `gem`, `Rack app`, `Ruby program`) have no static folder in this
  release. A plain `website` is itself a folder of static files: its
  files are already the App.

## The second release

| Stack | Sign in the code | Static folder |
| --- | --- | --- |
| Go | `http.FileServer(http.Dir("<dir>"))`, `http.StripPrefix(…, http.FileServer(…))`, `//go:embed <dir>` with `http.FS` | `<dir>` |
| Rust | `ServeDir::new("<dir>")` (tower-http), `include_dir!("<dir>")`, `#[folder = "<dir>"]` of rust-embed | `<dir>` |
| Cloudflare Worker | `assets.directory` of a Wrangler file, when the folder is in the tree and holds no code part (19d) | the folder |
| PHP | `public/` of a Laravel app or a Symfony app | the PHP reader (issue 9) gives it |

Until the second release, "What the map did not look for" has the entry
`static and content folders of Go and Rust code` (no place).

# How a reader finds a content folder

The reader looks for a **path that is a fixed text** in a call that
reads files. It resolves the path to a file or a folder of the tree.

## The first release

| Reader | Calls | A path is |
| --- | --- | --- |
| JavaScript | `readFile`, `readFileSync`, `readdir`, `readdirSync`, `opendir`, `createReadStream`, `stat`, `existsSync` of `fs`, `node:fs`, `fs/promises`, `node:fs/promises`; `import.meta.glob(…)`; `glob(…)` of `astro/loaders` (key `base`) | a string; `path.join` or `path.resolve` of `process.cwd()`, `__dirname` or `import.meta.dirname` and strings |
| Ruby | `File.read`, `File.readlines`, `File.open`, `File.foreach`, `Dir.glob`, `Dir[…]`, `Dir.children`, `Dir.each_child`, `YAML.load_file`, `JSON.load_file` | a string; `Rails.root.join(…)` or `File.join(…)` of `Rails.root`, `__dir__` or `File.dirname(__FILE__)` and strings |

- A path from `process.cwd()` or `Rails.root` starts at the App folder.
  A path from `__dirname`, `import.meta.dirname` or `__dir__` starts at
  the folder of the file. A plain string starts at the App folder.
- A glob (`content/**/*.mdx`) stops at its first piece with `*`, `?`,
  `[` or `{`: `content`.
- A path that leaves the repository gives nothing.
- A path that is not a fixed text gives the entry `content folders that
  the code names by a path that is not a fixed text`, with the place, as
  the addresses of 22a do. Only a call of the list above gives it.

## From the path to the folder

The **content folder of a path P** is the first folder, from the root of
the repository down to P, that holds no code part at any depth and is not
the folder of an App.

| Path P | Folders on the way | Content folder |
| --- | --- | --- |
| `content/lessons/intro.mdx` | `.` has code; `content` has none | `content` |
| `src/data/terms.json` | `src` has code; `src/data` has none | `src/data` |
| `src/terms.json` | `src` has code; no folder after it | none: the file stays a file of its part |
| `public/data/prices.json` in a Next.js app | `public` is the static folder | the static folder, with a line "reads" |

- **No part** when the folder is left out (tests, scripts, built output,
  third-party code, 19b and 27b), or when it is `docs` at any depth (the
  owner, 2026-12-23; see open question 2).
- **The line:** from the part that holds the call (the file, as each line
  of the reader) to the folder, the new fact `reads-folder`, approximate
  (dashed), word "reads". It is approximate because the reader parses the
  text of the code with no type check, as for `Calls` (22c).
- Two reads of the same folder by one file give one line.

## The second release

| Reader | Calls |
| --- | --- |
| Go | `os.ReadFile`, `os.ReadDir`, `os.Open`, `filepath.Glob`, `fs.ReadDir`/`fs.ReadFile` of an `embed.FS`; `//go:embed <dir>` |
| Rust | `include_str!`, `include_bytes!`, `include_dir!`; `std::fs::read_to_string`, `read`, `read_dir`, `File::open` with a string |

The Rust reader does not look inside macro calls today ("Rust code inside
macro calls"). The second release reads the first string of these three
macros only.

# The files

The folder part **owns the files in its folder** that no code part owns
(02b, "The files of a part"). So:

- A change of a lesson marks the content folder as changed (D126). The
  App no longer changes for it.
- A part that reads or serves a changed folder gets "may be affected", by
  the rule that exists for each used part (glossary).
- The impact view of the folder shows each part that reads or serves it.
- A code file in a static folder (a script that an `index.html` loads,
  19b) stays a code part of the App. Its folder part (`js-folder:public`)
  stays too. The static folder part owns only the other files. The two
  boxes have different words ("folder" inside the App, "static folder" on
  level 1). This is rare: a framework puts its code in `src/`.
- When a Worker serves a static folder that holds no code part (19d, step
  2.1), the line of 19d goes to the static folder part.

# What the map did not look for

New entries (02b):

| Text | Place | Until |
| --- | --- | --- |
| `content folders that the code names by a path that is not a fixed text` | each call | always |
| `a static folder that a configuration of the framework moves` | none | always |
| `static and content folders of Go and Rust code` | none | the second release |
| `where the website shows a content folder` | none | always |

A repository with no static folder and no content folder gets only the
general entries. The map then says clearly what it did not look for, as
AGENTS.md asks for each stack.

# Related

- [28b: the work](/spec/28b-content-and-static-work.md)
- [The parts inside an App](/spec/19b-js-inside.md)
- [The website that a Worker serves](/spec/19d-served-website.md)
- [Websites, APIs and pages](/spec/22c-website-api-pages.md)
- [The Ruby reader: inside](/spec/27b-ruby-inside.md)
- [The content of a part](/spec/02b-part-content.md)
- [The parts](/spec/02a-parts.md)
