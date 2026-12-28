---
type: Spec
title: "ikarita spec — the TypeScript and JavaScript reader: files, Apps, words and limits"
description: "How the TypeScript and JavaScript reader finds its files and its Apps (packages, plain websites, Worker projects), gives their word, outputs and tags, which configuration it reads as data, its parser, its limits and its speed."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-28T20:29:03+09:00" }
---

This file is the first of five files on the TypeScript and JavaScript
reader of `0.1.0-alpha.5` (D213). It specifies the files that the reader
reads, the Apps, their word, outputs and tags, the parser, the limits and
the rules of sameness. The other files are:

- [The parts inside an App](/spec/19b-js-inside.md): folders, files, what
  is left out, the one-time helpers, the descriptions;
- [The imports](/spec/19c-js-imports.md);
- [The website that a Worker serves](/spec/19d-served-website.md), and
  what the reader needs from the model and the core;
- [The examples](/spec/19e-js-examples.md).

The word "JavaScript" below means TypeScript and JavaScript, except where
the text names one of them.

**Out of scope of this release** (D213): databases, outside services,
jobs, addresses in a text, the routes and pages of frameworks, timers.
The reader gives no entry point. Later releases add them:
`0.1.0-alpha.7` the packages, variables and jobs
([21a](/spec/21a-services-databases.md), [21c](/spec/21c-jobs.md)),
`0.1.0-alpha.8` the addresses, the calls of a website and the pages and
routes of Next.js, Astro and SvelteKit ([22a](/spec/22a-addresses.md),
[22c](/spec/22c-website-api-pages.md)).

# Rules for the whole reader

- The reader identifier is `js`. It comes after `wrangler` in the reader
  order.
- It reads only the files of the list that the core gives
  ([The reader boundary](/spec/03a-reader-boundary.md)). A file that git
  ignores is not in the list, so it does not exist for the reader. A
  symbolic link is not in the list either: the reader never follows one.
- It runs no command: no `node`, `npm`, `pnpm`, `yarn`, `bun` or `tsc`. It
  installs nothing, builds nothing and uses no network (D59).
- **It never runs code of the repository.** A configuration file that is
  JavaScript (`next.config.js`, `vite.config.ts`) counts only by its name.
  The reader does not read a value from it.
- It asks the file system only to read a file of the list. It resolves
  each path by a compare with the list, byte for byte. So a path with the
  wrong letter case has the same result on macOS and on Linux.

**The code files** are the files with the extension `ts`, `tsx`, `mts`,
`cts`, `js`, `jsx`, `mjs` or `cjs`, in lowercase.

**The component files** are the files with the extension `vue`, `svelte`
or `astro`. Since `0.1.0-alpha.12` the reader reads their script blocks
([25a](/spec/25a-component-files.md), D376 to D382): a kept component
file is a part, as a code file is. They still show that a package is an
App.

# The configuration that the reader reads as data

| File | What the reader takes |
| --- | --- |
| `package.json` | `name`, `description`, `main`, `module`, `types`, `browser`, `bin`, `exports`, `imports`, the names and values of the four lists of dependencies, `scripts` (the text only, see "Run signs") |
| `tsconfig.json`, `jsconfig.json`, and each file that they extend or reference | `extends`, `references`, `compilerOptions.baseUrl`, `paths`, `outDir`, `rootDir` |
| `wrangler.json`, `wrangler.jsonc`, `wrangler.toml` | `main`, `assets.directory`, `site.bucket`, `pages_build_output_dir` |
| `*.html` in an App or a website | the `src` of each `<script>` |

- Each JSON file is read with the rules of JSON and JSONC of
  [The Wrangler reader](/spec/06a-wrangler-reader.md), "The parse":
  comments, a trailing comma, a byte order mark, no recursion. The parser
  moves from the crate of the Wrangler reader to a small crate that both
  readers use.
- The reader takes the Wrangler files by the rules of `06a`, also the
  order of preference in one folder. It reads them itself, because no
  reader reads the facts of another one (D78).
- **It reads no lock file** (`package-lock.json`, `pnpm-lock.yaml`,
  `yarn.lock`, `bun.lock`), so their size has no effect.
- **It reads no list of workspaces** (`workspaces`,
  `pnpm-workspace.yaml`). Reason: each `package.json` is a candidate, and
  a package is found by its name. So npm, pnpm, yarn and bun have one
  rule, and a package that is not in the list is also on the map. Real
  repositories have such packages: a website in `web/` with its own
  `package.json`, built by a script of the root.

# The Apps

An App is a unit that runs or is built (D204). Each App has one **App
folder**, and a folder has at most one App. A code file belongs to the App
with the deepest App folder that contains it.

| Field | Value |
| --- | --- |
| kind | `js-app` |
| role | `app` |
| stable name | `js-app:<App folder>`, for example `js-app:web`, `js-app:.` |
| label | the `name` of the `package.json`; else the App folder; `.` for the root folder |
| parent | none |
| `code` | the `package.json`; else the Wrangler file; else the `index.html`; else the entry file (`19b`); line null |
| `folder` | the App folder |
| `ownFiles` | its `package.json`, `tsconfig.json`, `jsconfig.json`, Wrangler file and configuration files in the App folder |

The stable name is the folder, not the package name. Reasons: a folder is
unique and a package name is not; and a website that gets a
`package.json` later stays the same part.

The reader finds the Apps in four steps. Each step sees only what the
steps before it did not take.

## Step 1: packages

A **candidate** is each `package.json` that is not in a skipped path
(`03a`), not in a folder that `19b` leaves out by its name, and not in a
folder named `template` or `templates` (the start of a new project, not a
part of this one).

A candidate is a **package** when it has at least one **run sign**:

1. `dependencies` is not empty;
2. it has `main`, `module`, `browser`, `exports` or `bin`;
3. another `package.json` of the repository names it in `dependencies`,
   `peerDependencies` or `optionalDependencies`;
4. its folder holds an `index.html`, or a configuration file of a
   framework of the table "The word", for example `vite.config.ts`;
5. a text of `scripts` has a word that is the path of a code file of this
   package that is not left out, for example `node src/main.ts`;
6. the `main` of a Wrangler file is a code file of this package, and the
   Wrangler file is in the folder of the package or above it.

A candidate with no run sign is a **holder of tools**: it has only
`devDependencies` and scripts such as `lint` or `test`. The reader then
continues as if this `package.json` did not exist.

**A package is an App only when something is left in it:** a code file that
`19b` keeps, a component file, or an `index.html`. This last test decides
the root `package.json`:

| Root `package.json` | Result |
| --- | --- |
| A Rust or Go repository; only `devDependencies` (a linter, `wrangler`, a browser test tool) | no run sign: no box |
| It has `dependencies` and the scripts that build `web/`; its own code is only in `scripts/` and `eslint.config.mjs` | a package with nothing left: no box |
| A workspace root with `pnpm -r build` | no run sign: no box |
| A Next.js app in the root folder, with workspace packages in `packages/` | an App, and one App for each package |

**A crate or a Go module inside a package.** A code file belongs to the
nearest folder above it that has a package, a `Cargo.toml` or a `go.mod`.
When the nearest one is a `Cargo.toml` or a `go.mod`, the file is part of
that crate or Go module, as today, and it is no box. In one folder with
both, the package takes its code files.

## Step 2: Worker projects with no package.json

The folder of a Wrangler file with no package in it is an App in two
cases:

- its `main` is a code file of the list, in this folder, and no package
  folder is between them (`workers/mail/wrangler.jsonc` with
  `"main": "src/index.mjs"`);
- it has no `main`, it serves a folder that is below its own folder and
  not in the tree (`"directory": "./dist"`), and its folder holds an
  `index.html` or a code file that is kept.

When `main` is a build file of Rust (`crates/api/build/index.js`), the
Worker is the crate, and this step gives nothing.

## Step 3: plain websites

A folder is a **website** when it holds an `index.html`, no App of steps 1
and 2 contains it, and one of these is true:

1. a `<script src>` of the file names a code file of the list, as a path
   from this folder, with or without a `/` at its start;
2. a Wrangler file serves this folder;
3. the text starts with `<!doctype` or `<html` (after spaces, in any
   case), and it holds none of `{{`, `{%` and `<%`.

- Rule 3 keeps a website with no JavaScript, and refuses a template of a
  server (Askama, Jinja, ERB).
- These folders do not count: a folder that `19b` leaves out, and a path
  with a folder named `docs`, `template`, `templates` or `views`.
- The topmost such folder is the App. An `index.html` deeper in it is a
  page of it.
- A website can be inside a crate or a Go module. It is an App of its own,
  on level 1 (D31): `public/` of a crate is then a website that the crate
  can serve.
- **A website beside the folders of Rails** (D433). A package that only
  builds the browser code of a Rails app (below, D423) does not contain a
  website whose first folder below the package is not a folder of Rails:
  `app`, `bin`, `config`, `db`, `lib`, `log`, `public`, `spec`, `storage`,
  `test`, `tmp` or `vendor`. So `cli-site/index.html` next to `app/`
  is a website App of its own, as it is outside a Rails folder;
  `public/help/index.html` stays a file of the Rails app (example
  `ruby-rails-esbuild`).

A repository with 19 small folders, each with its own `index.html` and
`script.js`, gives 19 Apps. This is right: they are 19 programs.

## Step 4: programs with no package.json

A code file that is in no App, no crate and no Go module is **loose**. A
loose code file `index`, `main`, `server` or `app` (with a code extension)
that is in the root folder or directly in a folder of the root folder
makes that folder an App. The folders that `19b` leaves out do not count.

Each other loose file is no box. The map says so with one entry for each
folder of the root ("The entries").

## The browser code of a Rails app

Two Apps only build the code of an App of another reader, and the core
puts them inside it (27a, "One box for a Rails app"; D423): a package
whose scripts only build and test (for example `esbuild`, `tailwindcss`,
`bin/rails tailwindcss:build`, `node --test`), with no `main`, `module`,
`browser`, `exports` or `bin`, no framework, no `index.html`, no Wrangler
file and no other package that names it; and the folder `app/javascript`
of a folder with `config/importmap.rb` that has no App. The reader gives
them in the list `joins` of its facts. The second is an App with the word
`browser code` and one folder `app/javascript` with that word, which holds
its files. With no Rails app, each stays an App.

**From the PHP reader (release A of issue 9; 31a, D556, D604, D605)** a
PHP app is such an App too. The rules:

- In or below the folder of a Rails or PHP app, `vite`, `vp`, `mix` and
  `encore` are build commands, and a `vite.config.js` is no sign of a
  website. So a Rails app with Vite is one box now.
- The `package.json` in the folder of a PHP app joins it unless it shows a
  program or a website of its own.
- An `index.html` below the served folder of a PHP app gives no website.

# The word, the outputs and the tags

All three come from `package.json` and from file names. The reader reads
no value of a JavaScript configuration file.

## The word

The first row that is true gives the word of the App (D32, D204). "Names
X" means that one of the four lists of dependencies has X. But in a
package with `main`, `module` or `exports`, only `dependencies` and
`optionalDependencies` count, except for `electron`: a library for Next.js
names `next` in `peerDependencies`, and it is a `library`, not a
`Next.js app` (D237).

| Sign | Word |
| --- | --- |
| names `next`, or has `next.config.*` | `Next.js app` |
| names `nuxt`, or has `nuxt.config.*` | `Nuxt app` |
| names `astro`, or has `astro.config.*` | `Astro website` |
| names `@sveltejs/kit` | `SvelteKit app` |
| names `@react-router/dev` or `@remix-run/dev` | `React Router app` |
| names `@angular/core` | `Angular app` |
| names `expo` or `react-native` | `React Native app` |
| names `electron` | `Electron app` |
| its code is the `main` of a Wrangler file | `Worker` |
| has `vite.config.*`, and an `index.html` in its folder or in a folder directly in it, or a Wrangler file serves its folder or a folder in it | `Vite website` |
| names `vue`, and the App holds a `.vue` file (D383) | `Vue app` |
| names `svelte`, and the App holds a `.svelte` file (D383) | `Svelte app` |
| a Wrangler file serves its folder or a folder in it, and it has no `bin` (D238) | `website` |
| has `bin` | `command-line program` |
| has `main`, `module` or `exports`, and neither an `index.html` nor sign 5 | `library` |
| has an `index.html` in its folder | `website` |
| a package with none of these | `Node.js program` |
| an App of step 4 | `JavaScript program` |

`*` is `js`, `mjs`, `cjs`, `ts`, `mts` or `cts`. The table is fixed, in one
place in the code. A library of components that has `vite.config.ts` for
its tests has no `index.html`, so it stays a `library`.

## The outputs

| Output | When |
| --- | --- |
| `library` | `main`, `module` or `exports`, and no other output |
| `binary` | `bin`, or the words `Node.js program` and `JavaScript program` |
| `worker` | its code is the `main` of a Wrangler file |
| `desktop-app` | the word `Electron app` |
| `website` (new) | each word that ends in `website` or `app`, except `Electron app` and `React Native app`; also each other App with an `index.html` in its folder, but not these two |

An App can have several outputs. A React Native app has none in this
release.

## The tags

A tag is the name of a package of the fixed list, as written, when the App
names it in `dependencies`, `peerDependencies` or `devDependencies`. The
list, by the rule of `05b` (a web, interface, command-line or storage
framework, or an MCP library):

`next`, `nuxt`, `astro`, `vite`, `react`, `preact`, `vue`, `svelte`,
`solid-js`, `@angular/core`, `lit`, `@hotwired/stimulus`, `three`, `expo`,
`react-native`, `electron`, `@tauri-apps/api`, `express`, `fastify`,
`hono`, `koa`, `@nestjs/core`, `@trpc/server`, `graphql`, `commander`,
`yargs`, `drizzle-orm`, `prisma`, `@prisma/client`, `kysely`, `typeorm`,
`mongoose`, `pg`, `postgres`, `mysql2`, `redis`, `ioredis`,
`better-sqlite3`, `better-auth`, `@modelcontextprotocol/sdk`,
`@modelcontextprotocol/server`.

Only an App has tags. `vite` in `devDependencies` is a fact of how the
website is made, so this list also counts. A package of the repository is
never a tag.

# The parser

The reader parses with `tree-sitter` 0.26 (D208) and two grammars:

| Crate | Version | Licence | Its need | For |
| --- | --- | --- | --- | --- |
| `tree-sitter-typescript` | 0.23.2 | MIT | `tree-sitter-language` 0.1 | `ts`, `mts`, `cts` with the grammar TypeScript; `tsx` with TSX |
| `tree-sitter-javascript` | 0.25.0 | MIT | `tree-sitter-language` 0.1 | `js`, `jsx`, `mjs`, `cjs`, also with JSX |

Checked on 2026-12-17 on crates.io: these are the newest versions, the
licence is in the list of [The libraries](/spec/16d-libraries.md), and
neither names a Rust version. Both build with Rust 1.89, with
`tree-sitter` 0.26.13 and `tree-sitter-language` 0.1.7, the versions of
`Cargo.lock`.

**The cost**, measured on macOS (Apple silicon) with Rust 1.89, release,
LTO and `strip`:

| Grammars | Size of a small program | More |
| --- | --- | --- |
| none | 387 KB | |
| JavaScript | 800 KB | 0.4 MB |
| TypeScript and TSX | 3 277 KB | 2.9 MB |
| all three | 3 690 KB | 3.3 MB |

The binary of ikarita had 10.48 MB and has 14.53 MB with the reader: 4.05 MB
more. That build had no LTO and no `strip`, so this is more than the 3.3 MB
of the small program. With the `strip` of D248, the binary has 12.36 MB. The C
code needs about 4 seconds of processor time; the time of a full build
does not change in a way that can be measured. TSX alone cannot replace
TypeScript: it refuses `<string>value`.

**Special code**, each case tried with these versions:

| Code | Result |
| --- | --- |
| A text in JSX or in a string that looks like an import; a regular expression with `//` or a quote | right: no false import |
| JavaScript with Flow types | the JavaScript grammar refuses it. The reader then parses the file a second time with TSX, which reads the simple forms. Exact object types and `(x: any)` stay an error. |
| `export type * from "./x"`, `import defer`, a `&` that begins no entity in the text of a JSX attribute (`href="/x?a=1&b=2"`), some nested template strings | valid code that the grammar does not know: an error |
| A conflict of git, a half-written function | an error |

## A template with a type before it

(D1109) The grammar of TypeScript does not know a type before a template:
`` prisma.$queryRaw<Room[]>`SELECT …` ``, `` sql<number>`count(*)` ``. It gives an
error for `Room[]` and for `{ id: string }[]`, and it reads `Room` as two
comparisons, with no error. TypeScript and Next.js read each of them. The form is
usual with Prisma: in one public repository, 114 of the 135 files with an error had it.

So the reader parses a TypeScript or TSX text with spaces in place of each such
type. Each other byte and each line stays at its place. A `<…>` is such a type only
when the three are true, so a text with HTML or a comment never changes:

1. It is directly after a name, `)` or `]`, and directly before a backtick.
2. It parses as the types of a name.
3. The tree of the text without it has a call with a template at that place.

The hash of the code of a description (29a) uses the tree of the grammar alone, so
no description becomes old.

## An `&` alone in the text of JSX

(D1110) JSX takes the `&` of `Save & Close` for a sign of the text. The grammar wants
an entity (`&amp;`, `&#38;`, `&nbsp;`) and gives an error, so the component lost what it
uses. When the tree of a TSX or JavaScript file has an error, the reader parses the text
again with another sign in place of each such `&`:

1. It looks at each `&` that is alone (no `&&`, no `&=`) and begins no entity.
2. It parses the text one time with `|` in their place: `a | b` is good code too, so an
   `&` in code gives no new error.
3. An `&` counts only when this tree has JSX text at its place, in an element with its two
   tags and no error. When the others are in code, in a string or in an attribute, the
   reader parses the text again with a space in place of the ones that count only.

The facts come from the text of the file, so each other `&` stays in them. A template
with a type (above) and an `&` in one file use the same second parse. A file with no
error and no such template has one parse. The hash of the code of a description uses the
tree of the grammar alone here too.

## A file with an error

Of 2 663 kept files of 30 real repositories, 2 have an error in the tree,
and both are valid code. So an error of the parser does not prove an error
in the file, and to lose all imports of such a file is wrong. The rule
(D229):

1. The file stays a part.
2. The reader takes each `import` and `export … from` statement that is
   directly at the top of the file and whose module name is a string with
   no error. It takes no `require` and no `import(…)`, because the parser
   can read the text of a comment or a string as code after an error.
   It also takes each name that a statement at the top exports, when the name
   is before the first error of the statement, and an `export default` there: a
   route or a server action with a body that the parser cannot read is still one
   (D1109). A request that reaches this body has the gap `The map cannot read a
   part of <file>, and this code uses it.`
3. The reader gives the description as usual, when the comment is before
   the first error.
4. The map gets the entry `JavaScript and TypeScript files that the map
   reads only in part`, with the place of the file. It does not say
   "syntax error", because the file can be valid.

A file that a limit refuses, or that is not UTF-8, gives no fact from its
content, and the entry `files too large or too deeply nested to read`.

# The limits

| Limit | Value | Over the limit |
| --- | --- | --- |
| A code file | 4 MiB | refused, not read |
| Tokens of a code file | 500 000 | refused; counted before the parse by a linear scan that is never lower than the leaves of the tree, as in [The Go reader](/spec/05a-go-reader.md) |
| Time of one file in the parse child | 60 seconds | refused (D163) |
| Imports of one file | 10 000 | the first 10 000 count; the entry `JavaScript and TypeScript files with imports over the limit of the map` |
| A JSON, TOML or HTML file | 10 000 000 bytes, 1 000 levels | a file that cannot be read (below) |
| `paths`, `exports`, `imports` of one file | 1 000 patterns, 100 targets for each | the rest is ignored; the file counts as one that cannot be read |
| A chain of `extends` or `references` | 16 files, each file one time | the chain stops |
| Kept code files of the repository | 20 000, in byte order | no box for the others; the entry `code files over the limit of the map` |

- The largest real file of the test has 64 601 tokens.
- tree-sitter is linear on each of 13 hostile texts (an open bracket, `a<`,
  `async(`, an open template, …), from 100 KB to 1 MB. The worst is `a<`
  in TypeScript: 1.35 GB for 1 000 000 tokens. The limit of 500 000 tokens
  keeps it at about 700 MB, as for Go, and only in the parse child.
- The reader parses in **the parse child**
  ([The command runner](/spec/03e-command-runner.md)), one request for
  each file, as the Rust reader does. A child that stops loses only that
  file. The reader walks a tree with a cursor, not by recursion.

**A configuration file that cannot be read** (not valid JSON, too large,
not UTF-8) does not stop the tool (D228):

- a `package.json` counts as `{}`; its folder is then an App only by run
  signs 3 to 6;
- a `tsconfig.json` gives no paths;
- the map gets the entry `configuration files of JavaScript that cannot be
  read`, with the place.

This is different from a broken `Cargo.toml`, which stops the tool (D127).
Reasons: the folder gives the part here, not the content; and a Rust
repository with a template `package.json` must not lose its map after an
update. A broken Wrangler file still stops the tool, by `06a`.

**A path that leaves the repository** (`../../../etc/x`) is never read: a
path with more `..` than folders has no result.

# The speed

**Measured** in `0.1.0-alpha.5`: 1.04 seconds for 1 000 files of 5 KB, and
0.48 seconds for 1 000 files of 1 KB ([ticket 23](/build/tickets/23-js-reader.md)).

The goal: 1 000 code files (about 5 MB) in at most 1 second for the whole
command `ikarita map`, on the computer of the measures of
[ticket 22](/build/tickets/22-parse-in-a-child-process.md). There, 1 030
Rust files need 1.2 seconds and 741 Go files 0.44 seconds. A trial program
with the rules of these files, with no parse child, needs 0.36 seconds for
536 parsed files of 5.8 MB, and 0.14 seconds for 418 files of 1.5 MB.

The work is linear in the files, the imports and the patterns: the reader
keeps the nearest App, `package.json` and `tsconfig.json` of each folder.

# The entries of what the map did not look for

Each entry has the place of the file, and the line when one applies.

| Text | One entry for |
| --- | --- |
| `imports of a file that the repository does not hold` | each import |
| `imports of a file that the map leaves out` | each import |
| `imports of a name that no package.json declares` | each name, at its first place |
| `imports of a package name that two packages of the repository have` | each import |
| `imports that leave the repository` | each import |
| `imports whose module is not a fixed text` | each file, at its first line |
| `files that JavaScript loads with new URL or import.meta.glob` | each file, at its first line |
| `scripts of component files in a language that the map cannot read` | each file, at the tag of its first such block (D378) |
| `components that a template uses with no import line` | the repository, place null, when it keeps a component file (D385) |
| `components and functions that the framework imports with no import line` | the `package.json` of each Nuxt app, and of each App that names `unplugin-vue-components` or `unplugin-auto-import` (D385) |
| `calls to a route of a Next.js app with a variable in place of a fixed word, or with an address from a property, an object or a function` | the repository, place null, when it has a Next.js app ([33g](/spec/33g-request-map-nextjs.md), D920) |
| `JavaScript and TypeScript files outside a package and a website` | each crate, each Go module, and each folder of the root with loose files: the first file. A file that `19b` leaves out, and a file of a package with nothing left, do not count (D235) |
| `JavaScript and TypeScript files that the map reads only in part` | each file |
| `JavaScript and TypeScript files with imports over the limit of the map` | each file |
| `configuration files of JavaScript that cannot be read` | each file |
| `code files over the limit of the map` | the repository: the first file with no box |

# Sameness

The same tree gives the same facts (D69, D72). The reader reads the files
in byte order. No fact depends on `node_modules`, on an installed program
or on the case rule of the file system. Where several rules can give a
result, the order of the tables decides.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D18, D57, D59 | Rules for the whole reader |
| D32, D204 | The Apps; The word |
| D433 | Step 3: plain websites (a website beside the folders of Rails) |
| D35 | The tags |
| D36 | The outputs |
| D46, D209 | The entries; Rules for the whole reader (the component files) |
| D163 | The limits |
| D208 | The parser |
| D220, D221 | The Apps |
| D227 | The configuration that the reader reads as data; The word, the outputs and the tags |
| D228 | The limits |
| D229 | The parser; The speed |
| D1109 | A template with a type before it; A file with an error |
| D1110 | An `&` alone in the text of JSX |

# Related

- [The parts inside an App](/spec/19b-js-inside.md)
- [The imports](/spec/19c-js-imports.md)
- [The website that a Worker serves](/spec/19d-served-website.md)
- [The examples](/spec/19e-js-examples.md)
- [The reader boundary](/spec/03a-reader-boundary.md)
- [The Go reader](/spec/05a-go-reader.md)
- [The Wrangler reader](/spec/06a-wrangler-reader.md)
- [The libraries](/spec/16d-libraries.md)
- [What role does each part have?](/wayfinder/tickets/16-what-role-does-each-part-have.md)
