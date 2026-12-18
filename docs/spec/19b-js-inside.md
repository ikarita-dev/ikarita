---
type: Spec
title: "ikarita spec — the TypeScript and JavaScript reader: the parts inside an App"
description: "How the TypeScript and JavaScript reader makes the folder and file parts of an App, what it leaves out (tests, stories, configuration, scripts, build output, one-time helpers), and where a description comes from."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-19T09:20:00+09:00" }
---

This file is the second of five files on the TypeScript and JavaScript
reader. [The first file](/spec/19a-js-reader.md) gives the words "App",
"App folder" and "code file".

# Folders and files

Each code file that the reader keeps is a part. Each folder between the
App folder and a kept file is a part (D205).

| Field | Folder | File |
| --- | --- | --- |
| kind | `js-folder` | `js-file` |
| role | `inside` | `inside` |
| word | `folder` | `TypeScript file` (`ts`, `tsx`, `mts`, `cts`), else `JavaScript file` |
| stable name | `js-folder:<path>` | `js-file:<path>` |
| label | the name of the folder | the name of the file, with its extension |
| parent | the folder that contains it, else the App | the same |
| `code` | its index file; else its first kept code file in byte order, at any depth; line null | the file, line null |
| `folder` | the path | null |
| `ownFiles` | none | the file |
| outputs, tags, entry points | none | none |

Example: `web/src/pages/Home.tsx` in the App `js-app:web` gives
`js-folder:web/src`, `js-folder:web/src/pages` and
`js-file:web/src/pages/Home.tsx`.

- The path is from the root of the repository, as for a Go package, so it
  is unique. A name can hold characters of a framework: `[slug]`,
  `(shop)`, `@modal`, a space. The stable name keeps them.
- A folder with no kept code file in it, at any depth, is no part.
- When the App folder also has a `Cargo.toml` or a `go.mod`, its folder
  parts claim no `folder`. So the files that are no code stay with the
  crate or the Go module (D234).
- A folder of a nested App belongs to that App. The outer App has no box
  for it.
- **A component file** (`.vue`, `.svelte`, `.astro`) is a part as a code
  file is, with the word `Vue component`, `Svelte component` or `Astro
  component` (25a, D379).
- **Files that are not code** (CSS, JSON, pictures) are
  files of the deepest folder part that contains them, by `folder`
  ([The content of a part](/spec/02b-part-content.md)). They are no boxes.
- **An HTML file is a page** of the deepest folder or App that contains it
  (D205), with the label = its path from the App folder and the pattern
  `html-page`. From `0.1.0-alpha.8`, a file in the static folder of a
  framework has the path that the website serves (`/help/a.html`, D333,
  [22c](/spec/22c-website-api-pages.md), "A static file"). The files that the next section leaves out, and the files
  in `docs`, `template`, `templates` and `views`, are no pages (D238: a
  document of the project is no page of the App, as `docs/` is no website
  in 19a).

## The index file

The **index file** of a folder is the first of `index.ts`, `index.tsx`,
`index.mts`, `index.cts`, `index.js`, `index.jsx`, `index.mjs`,
`index.cjs` that is kept.

It is a box of its own, as each other code file (D205). It is not joined
with its folder, as `mod.rs` is with its Rust module. Reason: for many
programs, `src/index.ts` is the start of everything. If it were the code
of `src`, each of its imports would go from a part to a part inside it,
and the map would draw no line from the start of the program.

## A folder that holds only one folder

Many Apps have only `src/`, and then `src/` has only `app/`. The reader
gives the true folders and joins nothing. Reason: if the reader joined
them, one new file next to `src/` would move each part of the App, and the
change view would show all of them as changed.

The page goes through such a folder: a click on a box whose only content
is one folder shows the content of that folder, with each name in the path
(`shop › web › src`, D210). The page specs give this rule; see
[the needs](/spec/19d-served-website.md).

# What is left out

The map shows what runs the App (D203). A left-out file is no box and
gives no relation. It is in `notOwned`, so a change of a test does not mark
a part as changed (D126). Only a configuration file in the App folder is in
`ownFiles` of the App, as its `package.json` is.

## By a name of a folder

The folder is at any depth below the root, compared in lowercase:

| Reason | Folders |
| --- | --- |
| third-party code | `vendor`, `vendors`, `third_party`, `third-party`, and the skipped folders of `03a` (`node_modules`, `target`, a name that starts with `.`) |
| tests | `test`, `tests`, `__tests__`, `__mocks__`, `__fixtures__`, `__snapshots__`, `fixtures`, `testdata`, `e2e`, a name that starts with `e2e-`, `cypress`, `playwright` |
| benchmarks | `bench`, `benches`, `benchmark`, `benchmarks`, `perf` |
| examples | `example`, `examples` |
| stories | `stories`, `__stories__` |
| built output | `dist`, `coverage`; also `build` and `out`, only directly in an App folder |
| generated | `generated`, `__generated__` |
| scripts | `migrations`, `seeds`; also `script` and `scripts`, when no folder before it from the App folder is `src`, `app`, `public`, `static`, `assets` or `www`, and not in a plain website |

`src/scripts/menu.ts` is code of a page, so it stays. `build` deeper in
the code (`src/build/plan.ts`) is a normal folder.

## By the name of a file

`<x>` is any text.

| Reason | Files |
| --- | --- |
| types only | `<x>.d.ts`, `<x>.d.mts`, `<x>.d.cts` |
| tests | `<x>.test.<ext>`, `<x>.spec.<ext>`, `<x>.e2e.<ext>`, `<x>.cy.<ext>`, `<x>.test-d.<ext>` |
| benchmarks, stories | `<x>.bench.<ext>`; `<x>.stories.<ext>`, `<x>.story.<ext>` |
| minified | `<x>.min.<ext>` |
| generated | `<x>.gen.<ext>`, `<x>.generated.<ext>` |
| configuration | directly in the App folder, or in a holder of tools: `<x>.config.<ext>`, `<x>.conf.<ext>`, `<x>.setup.<ext>`, `<x>.workspace.<ext>`, `gulpfile.<ext>`, `Gruntfile.<ext>` |

## By the text of a file

- **Minified:** more than 5 000 bytes, with more than 300 bytes for each
  line on average. Such a file is a built or a copied file, or a table of
  data.
- **Generated:** one of the first 5 lines holds `@generated`,
  `DO NOT EDIT` or `Do not edit`.

## An import brings a file back

A file that is left out as **generated, a script or configuration** is kept
when a kept file of the same App imports it, also through other such files.
Reason: the App then runs it. A router often writes `routeTree.gen.ts`,
and the App imports it.

An **entry file** is also always kept: the `main` of a Wrangler file; a
file that a `<script src>` loads; a file that `main`, `module`, `exports`
or `bin` of the package names; and `index`, `main`, `server`, `app`,
`worker`, `middleware`, `instrumentation` or `proxy` with a code extension,
directly in the App folder or in its `src/`.

Tests, benchmarks, examples, stories, types, minified files, built output
and third-party code never come back.

# One-time helpers

A one-time helper is code that only a script uses: the text of one e-mail,
a tool that moves old data. D203 says that it is no box. The reader
recognises it with no setup, by one rule (D223):

> A code file is a helper when a left-out script or configuration file
> reaches it by imports, it is not an entry file, and no other kept code
> reaches it.

The steps, for the whole repository:

1. S = the files that the scripts and the configuration files reach by
   imports, with any number of steps.
2. K = the kept files that are not in S, and the entry files.
3. A file of S that K does not reach is a helper. It is left out.

- A file that nothing imports is **not** a helper. A framework loads many
  files by their name (a page, a route, a controller). When the reader
  cannot decide, the part stays on the map.
- A file that only tests import stays too, for the same reason.
- A package whose code files are all helpers has nothing left, so it is no
  App. So a package that only scripts import goes away with no rule of its
  own.

On the real projects of the test, this rule found 11 files in 4
repositories. 4 of them are one-time texts and a small client in a `lib/`
with 83 files. 3 others were the only code left in a root package that
holds tools, and without the rule that package would be a useless box.

**Rust and Go do not get this rule in this release.** Their maps keep the
same parts as in `0.1.0-alpha.4`. Reason: a crate or a Go package is named
by a manifest, so the sign is weaker there, and a part that goes away in
an update looks like a removed part.

## The quiet line

D203 wants one quiet line that names what is left out. The reader gives
for each App and each reason the number of files:
`{ app, reason, files }`, with the reasons `tests`, `benchmarks`,
`examples`, `stories`, `scripts`, `helpers`, `configuration`, `generated`,
`built`, `types`, `minified` and `third-party`. The page writes for
example: `Not on the map: 50 tests, 26 scripts, 4 helpers, 4 configuration
files.` The line is on the card of the App, and on its page in the
committed map (D232). A file of no App is not counted, so a Rust repository with a linter
in JavaScript gets no such line.

# Descriptions

| Part | Text of the manifest | Doc comment |
| --- | --- | --- |
| App | the `description` of its `package.json` | the file comment of its entry file |
| folder | none | the file comment of its index file |
| file | none | its file comment |

**The entry file of an App**, the first that is kept: the `main` of the
Wrangler file that runs it; the file of `exports["."]`, `module`, `main`,
then the first `bin`, as an import of the package finds it
([the imports](/spec/19c-js-imports.md)); the first `<script src>` of its
`index.html`; `index`, `main`, `server` or `app`, first in `src/`, then in
the App folder.

**The file comment** is the first comment of the file:

1. Skip the `#!` line, a directive (`"use client"`), and each comment that
   is for a tool or a licence: it starts with `/*!` or `///`, or holds
   `eslint-`, `@ts-`, `prettier-ignore`, `biome-ignore`, `SPDX`,
   `@license` or `copyright` (in any case).
2. The next comment is a `/** … */` or `/* … */` block, or a run of `//`
   lines, one on each line.
3. A section divider is never the file comment (D396): a comment whose
   first line of text, without the markers, starts with two or more of
   `─ ━ - = * # ~ _` (for example `// ── Clients ─────`,
   `// ===== Helpers =====` or `/* ----- */`). Else it is the file
   comment when one of these is true: an empty line comes
   after it; an `import`, or an `export … from` line, comes after it
   (D356); nothing comes after it; or it has the tag `@file`,
   `@fileoverview`, `@module` or `@packageDocumentation`.
   Else it describes the declaration after it, and the file has no
   description.
4. Remove the markers and, in a block, the ` * ` at the start of each line.
   Remove each tag line of step 3, but keep the text after the tag. The
   text stops at the first other line that starts with `@`.
5. **After the imports** (D356, D396): when the steps above give no file
   comment, the first comment that comes right after the last `import`
   (only empty lines between) is the file comment when an empty line or
   nothing comes after it, or when it has a tag of step 3: the same test
   as at the top of the file. A comment directly above a declaration
   describes that declaration (for example `// Reuse the connection pool
   across dev hot-reloads` above `const globalForDb = …`), however many
   lines it has. A section divider is never the file comment.
6. **A custom template** (D353): when `ikarita.toml` has a custom
   template and the file comment matches it, the description is only the
   text at the place of `{description}`. The fixed text of the template
   (for example `Summary: ` or ` * Team: web`) is not part of it. A file
   comment that does not match the template is read by steps 1 to 5
   ([23a](/spec/23a-description-templates.md), "Custom").

**A run of `//` lines counts**, although it is not a doc comment of the
language. Reason, from 2 663 real files: 1 046 start with a `//` or `/* */` text for
the file, and only 39 with a `/** */` text for it. Without `//`, the
map would say "no description in the code" under a file that has one. Go
has the same rule.

**A comment directly above a declaration, also in a component file**
(D399). The rule of step 3 applies at the top of the first script block
of a `.vue`, `.svelte` or `.astro` file too. Example: an Astro layout
starts with `// The frame of each page: head, font and colours.` and the
next line is `interface Props {`. The comment describes `Props`, so the
file gets no description. On a real Astro repository this was 1 file of
36. To make it the file comment, put an empty line after it, or the tag
`@file` (the template Doc comment writes it). The owner kept this rule on
2026-12-19 and can come back to it in a later work on descriptions.

The core cuts the first sentence, as for each reader. With no comment, the
map says "no description in the code" (D52). The reader never makes a
text from a name.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D35, D203 | What is left out |
| D52 | Descriptions |
| D353, D356, D396, D399 | Descriptions (after the imports; a section divider; a custom template; a comment above a declaration in a component file) |
| D126 | What is left out |
| D205, D222 | Folders and files |
| D210 | A folder that holds only one folder |
| D223 | What is left out; One-time helpers |
| D226 | Descriptions |

# Related

- [The TypeScript and JavaScript reader](/spec/19a-js-reader.md)
- [The imports](/spec/19c-js-imports.md)
- [The website that a Worker serves](/spec/19d-served-website.md)
- [The content of a part](/spec/02b-part-content.md)
- [The stable names](/spec/02d-stable-names.md)
