---
type: Spec
title: "ikarita spec — the website that a Worker serves"
description: "How the map gets the line from a Cloudflare Worker to the website that it serves, from assets.directory of the Wrangler file and with no build, and what the TypeScript and JavaScript reader needs from the model, the core and the page."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-26T14:31:46+09:00" }
---

This file is the fourth of five files on the TypeScript and JavaScript
reader. It specifies one relation between two readers (D78): a Worker, in
Rust or in JavaScript, serves a website. It also lists what the reader
needs from the model, the core and the page. Those files
([The parts](/spec/02a-parts.md), [The join](/spec/07e-core-join.md), the
page specs) change with the five roles (D204); until then, this list is the
request.

# The problem

A Wrangler file names the folder that the Worker serves:

```text
// wrangler.jsonc in the root folder
"main": "crates/shop-worker/build/index.js",
"assets": { "directory": "web/dist" }
```

Both paths are the result of a build. `web/dist` is not in git, so the
reader never sees it, and it must not build (D59). But the place of the
folder is a fact: a build folder is inside the folder of the App that
builds it, or it is a source folder that is in the tree.

# The fact

**The Wrangler reader gives the fact**, because the Wrangler file declares
it. For each scope of a Wrangler file (the top level and each environment,
`06a`) it reads:

| Key | Use |
| --- | --- |
| `main` | the code of the Worker |
| `assets.directory`, or `pages_build_output_dir`, or `site.bucket` | the served folder |

- Each path is relative to the folder of the Wrangler file. A path that
  leaves the repository gives no fact.
- An environment with no `main` or no `assets` takes the one of the top
  level, because Wrangler lets an environment inherit these keys.
- A value that is not a string makes the file broken (06a, "Errors"), as each other key
  that the reader reads (D134).
- A Wrangler file with no `main` has only files to serve. There is no code
  of a Worker, so there is no line.

For each pair (main M, served folder Y) the reader gives one `ServedFact`:
the two **paths**, the place of the key of the folder, and the folder as
the file writes it. It is a list of its own in the facts, not a
`UsesFact` with a stable name, because the reader does not know the parts
of the other readers (D234).

# The join

The core finds the two parts by their folders:

1. **From.** When the list has the file M and a part owns it, that part
   (`js-file:src/index.ts`). Else the App with the deepest `folder` at or
   above M. `crates/shop-worker/build/index.js` gives
   `crate:shop-worker`.
2. **To.** The first that applies:
   1. the App or the folder part whose `folder` is Y: the folder is in the
      tree (`public/`);
   2. the App with the deepest `folder` at or above Y, when it has the
      output `website`. `web/dist` gives `js-app:web`; `dist` gives
      `js-app:.`.
   In one folder with two Apps, the one with the output `website` counts.
3. **No relation and no entry** when both are the same part, or one
   contains the other.
4. **No relation and one entry** when step 2 finds nothing: `folders that a
   Worker serves and no website of the map holds`, with the place. But when
   the App above Y is the App of the Worker, there is no entry: a Worker
   that serves its own `static/` is complete.

**Exact or approximate** (D48, D225):

| Case | Fact | Line |
| --- | --- | --- |
| Y is in the tree (step 2.1, or 2.2 with Y in the tree) | `served-folder` | solid |
| Y is not in the tree, and the App of step 2.2 contains no other App with the output `website` | `served-folder` | solid |
| Y is not in the tree, and the App of step 2.2 contains another App with the output `website` | `served-folder-above` | dashed |

- An App **contains** another App when the folder of the other one is below
  its own folder.
- Reason for the solid line: the configuration declares that the Worker
  serves the folder, and the folder is in one website only.
- Reason for the dashed line: a build of the inner website can also write
  into that folder, for example `web/` with `outDir: "../dist"` in
  `vite.config.ts`. That value is in code, so the reader does not read it.
  The line goes to the nearest website above the folder, and the dashes say
  that it can be the other one.
- **The known limit of the solid line:** a website next to the target, not
  inside it, can build into the folder of the target, for example `admin/`
  with `outDir: "../web/dist"`. The line then goes to `web`, solid, and it
  is wrong. This is rare, and the map accepts it: a dashed line for it
  would make the line dashed in almost each repository with two websites.
- The core chooses between the two facts, because only the join knows the
  Apps. The Wrangler reader always gives `served-folder`.
- The item of `found` has `name` = the folder as the file writes it, so the
  card can say "serves `web/dist`".

When the App above Y is no website, the inner website gets no line: the
result is the entry of step 4.

## A Go or Rust program that serves a folder

From the second release of the static folders (28a), the Go and the Rust
reader give the same fact for a folder that the code serves or embeds:
`from` is the file with the call. The join is the one above, with these
additions:

- **To** can also be a static folder at or above Y.
- The core first makes the static folder of Y when Y is in the tree (28a,
  "Which App contains the folder"; D715). This is also the rule for a
  Worker.
- When step 2 finds nothing, the entry is not the one of the Worker: it is
  `folders that the code serves or holds and that are not in the
  repository`, or `folders that the code serves and that hold code of the
  map` (28a, D716).

A Go binary that embeds `web/dist`, with a website in `web/`: the line
"serves" goes from the Go package to `js-app:web`. There is no box for
`dist` and no second line.

# Examples

Each relation is exact, except where the table says it.

| Wrangler file | From | To |
| --- | --- | --- |
| `main: crates/shop-worker/build/index.js`, `directory: web/dist` | `crate:shop-worker` | `js-app:web` |
| `main: apps/worker/src/index.ts`, `directory: apps/web/dist` | `js-file:apps/worker/src/index.ts`; on level 1 its App | `js-app:apps/web` |
| `main: crates/api/build/index.js`, `directory: dist`, a Vite website in the root folder | `crate:api` | `js-app:.` |
| `main: crates/api/build/index.js`, `directory: dist`, a Vite website in the root folder and another one in `admin/` | `crate:api` | `js-app:.`, **approximate** (dashed): the build of `admin/` can also write `dist` |
| `worker/wrangler.toml` with `main = "build/index.js"`, `directory = "../web"`, a plain website | the crate in `worker` | `js-app:web` |
| `main: src/index.ts`, `directory: ./public/`, one package | `js-file:src/index.ts` | `static-folder:public`, inside the App: the static folder (28a, D501) |
| `main = "build/index.js"`, `directory = "public"` with only CSS, one crate | no line: `static-folder:public` is inside the crate (28a, D715) | |
| no `main`, `directory: ./dist` | no line | |

# What the reader needs

Each need is built in `0.1.0-alpha.5` (need 13: D243,
[12b](/spec/12b-page-map.md)).

From the model and the boundary (`02a` to `02d`, `03a`):

| # | Need |
| --- | --- |
| 1 | The kinds `js-app` (role App), `js-folder` and `js-file` (role Inside), with names of the form `<kind>:<path>`. A path can hold `[`, `]`, `(`, `)`, `@`, `+`, `,` and spaces. |
| 2 | The word on each part, not only on each kind: one kind `js-app` has many words ("The word" of [19a](/spec/19a-js-reader.md)). |
| 3 | The output `website`. |
| 4 | The facts `package-dependency`, `import` and `served-folder`, all exact, and `served-folder-above`, approximate. Only the core gives the last one, in the join. |
| 5 | A `ServedFact` with two paths, `fromPath` and `toPath`, for `served-folder` (D234). |
| 6 | A list `leftOut` of `{ app, reason, files }`, for the quiet line of D203 ([19b](/spec/19b-js-inside.md)). |
| 7 | The number of Vue, Svelte and Astro files in the list of languages that no reader reads (D209). The core can count by extension; `ts`, `js` and their forms then have a reader. |
| 8 | The text of a manifest for a `package.json`: the field `manifestDescription` gets a general meaning or name. |
| 9 | The pattern `html-page` for a page. |
| 10 | The order of ownership for parts with the same folder: the JavaScript parts come after the Rust and Go parts (D126), so that the files of a crate stay with the crate. |

From the core (`07a`, `07e`):

| # | Need |
| --- | --- |
| 11 | The join of this file. |
| 12 | The error `NothingToMap` also when each reader gives no part: the reader recognises a repository that has only a `package.json` for a linter. |

From the page and the committed map:

| # | Need |
| --- | --- |
| 13 | A box whose only content is one folder opens at the content of that folder, with the full path at the top. |
| 14 | A level with many boxes: real folders have 79, 81 and 146 files. |
| 15 | The quiet line, and the word "serves" for `served-folder` and `served-folder-above`. |

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D48 | The join |
| D59 | The problem |
| D78 | The fact; The join |
| D134 | The fact |
| D203, D209 | What the reader needs |
| D213 | The whole file (the line from a Worker to its website) |
| D225 | The fact; The join |

# Related

- [The TypeScript and JavaScript reader](/spec/19a-js-reader.md)
- [The parts inside an App](/spec/19b-js-inside.md)
- [The Wrangler reader](/spec/06a-wrangler-reader.md)
- [The core: the join by a shared name](/spec/07e-core-join.md)
- [The examples](/spec/19e-js-examples.md)
