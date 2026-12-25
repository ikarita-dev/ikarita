---
type: Spec
title: "ikarita spec — the TypeScript and JavaScript reader: the example repositories"
description: "The example repositories of the TypeScript and JavaScript reader, each with its files and the facts that its map must have."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-25T03:29:48+09:00" }
---

This file is the last of five files on the TypeScript and JavaScript
reader. It gives the example repositories (D77), each with its files and
its expected facts, in the form of
[Example repositories](/spec/03b-example-repositories.md). Each example
is in `testdata/examples/`, with its expected files.

**How to read an example.** The files are binding, each on its line; `·`
separates the lines of one file. A file with no text is free, but made up,
with no comment at its start and no import. "Parts" lists all the JavaScript
parts, "Uses" all the relations. A path alone stands for the part of that
file or folder: `src/a.ts` is `js-file:src/a.ts`, `src/` is
`js-folder:src`. `App web` is `js-app:web`. Each relation between files has
the fact `import`.

# Apps

## js-one-package

| File | Text |
| --- | --- |
| `package.json` | `{ "name": "shop-web", "description": "The web shop.", "dependencies": { "react": "^19.0.0" }, "devDependencies": { "vite": "^7.0.0" } }` |
| `vite.config.ts` | free |
| `index.html` | `<!doctype html><script type="module" src="/src/main.tsx"></script>` |
| `src/main.tsx` | `import { Cart } from "./Cart";` |
| `src/Cart.tsx` | `// Shows the cart. It has no state.` · (empty) · `export const Cart = () => <p>Don't import "./no" & stop</p>;` |

- **Parts:** `App .` (label `shop-web`, word `Vite website`, output
  `website`, tags `react`, `vite`, page `index.html`), `src/`,
  `src/main.tsx`, `src/Cart.tsx`.
- **Uses:** `src/main.tsx` → `src/Cart.tsx`, line 1.
- **Descriptions:** the App `The web shop.`; `src/Cart.tsx`
  `Shows the cart.`; `src/main.tsx` none.
- **Left out:** `configuration` 1.
- **Entry:** `… that the map reads only in part`, for `src/Cart.tsx`: the
  `&` alone is valid, and the grammar does not know it.

## js-workspace

| File | Text |
| --- | --- |
| `package.json` | `{ "name": "shop", "private": true, "scripts": { "build": "pnpm -r build" }, "devDependencies": { "typescript": "^5.9.0" } }` |
| `pnpm-workspace.yaml` | `packages: ["apps/*", "packages/*"]` |
| `apps/web/package.json` | `{ "name": "@shop/web", "dependencies": { "next": "^16.0.0", "@shop/money": "workspace:*" }, "devDependencies": { "@shop/testkit": "workspace:*" } }` (the key `@shop/money` on line 5) |
| `apps/web/app/page.tsx` | `import { format } from "@shop/money";` · `import type { Price } from "@shop/money/types";` |
| `packages/money/package.json` | `{ "name": "@shop/money", "exports": { ".": "./dist/index.js", "./types": "./src/types.ts", "./gone": "./gone.js" } }` |
| `packages/money/tsconfig.json` | `{ "extends": "../base.json", "compilerOptions": { "outDir": "dist", "rootDir": "src" } }` |
| `packages/base.json` | `{ "compilerOptions": { "strict": true, } } // a comment` |
| `packages/money/src/index.ts`, `packages/money/src/types.ts` | free |
| `packages/testkit/package.json` | `{ "name": "@shop/testkit" }` |
| `packages/testkit/index.js` | free |
| `tools/report/package.json` | `{ "name": "report", "scripts": { "start": "node main.mjs" } }` |
| `tools/report/main.mjs` | `import "@shop/money/gone";` |

- **Apps:** `App apps/web` (`@shop/web`, `Next.js app`),
  `App packages/money` (`@shop/money`, `library`), `App tools/report`
  (`report`, `Node.js program`, output `binary`; it is in no list of the
  workspace). The root has no run sign. `@shop/testkit` is only in
  `devDependencies` and has no run sign: no App.
- **Uses:** `App apps/web` → `App packages/money`, `package-dependency`,
  `apps/web/package.json` line 5. `apps/web/app/page.tsx` →
  `packages/money/src/index.ts` (line 1, through `outDir`) and →
  `packages/money/src/types.ts` (line 2, a type).
  `tools/report/main.mjs` → `App packages/money` (line 1: the target is
  not there).
- **Entry:** `JavaScript and TypeScript files outside a package and a
  website`, for `packages/testkit/index.js`.

## mixed-tools-only

A Cargo workspace with the crate `shop` in `crates/shop`.

| File | Text |
| --- | --- |
| `package.json` | `{ "private": true, "scripts": { "lint": "eslint ." }, "devDependencies": { "eslint": "^9.0.0" } }` |
| `eslint.config.mjs`, `scripts/check.mjs` | free |
| `crates/shop/assets/shop.js` | free |

- **Parts:** only those of the Rust reader. No JavaScript part, no left-out
  line.
- **Entry:** `JavaScript and TypeScript files outside a package and a
  website`, for `crates/shop/assets/shop.js`. The crate owns the file.

## js-root-with-nothing-left

`package.json` with `dependencies`, `eslint.config.mjs`, `scripts/a.ts`
(`import { slug } from "../lib/slug";`), `lib/slug.ts`, and `web/` with
`package.json` (`{ "name": "shop-web" }`), `vite.config.ts`, `index.html`
and `src/main.ts`.

- **Parts:** `App web`, `web/src/`, `web/src/main.ts`. The root package has
  only a script, a configuration file and a helper: no App.

## js-plain-website

| File | Text |
| --- | --- |
| `site/index.html` | `<!DOCTYPE html><script src="/js/menu.js"></script>` |
| `site/about/index.html` | `<!doctype html>` |
| `site/js/menu.js` | `import { open } from "/js/open.js";` |
| `site/js/open.js` | free |
| `site/scripts/theme.js` | free |
| `templates/index.html` | `<!doctype html>{{ title }}` |
| `docs/index.html` | `<!doctype html>` |
| `one.js` | free |

- **Parts:** `App site` (label `site`, word `website`, pages
  `about/index.html` and `index.html`), `site/js/`, its two files,
  `site/scripts/`, `site/scripts/theme.js`.
- **Uses:** `site/js/menu.js` → `site/js/open.js`.
- **Entry:** `… outside a package and a website`, for `one.js`.

## js-program-no-package

`server.js` (`const { read } = require("./lib/read");`) and `lib/read.js`,
and nothing else.

- **Parts:** `App .` (label `.`, word `JavaScript program`, output
  `binary`), `server.js`, `lib/`, `lib/read.js`.
- **Uses:** `server.js` → `lib/read.js`.

## js-worker-no-package

`workers/mail/wrangler.jsonc` (`"main": "src/index.mjs"`),
`workers/mail/src/index.mjs`; `page/wrangler.jsonc`
(`"assets": { "directory": "./dist" }`, no `main`), `page/index.html`,
`page/src/list.js`.

- **Apps:** `App workers/mail` (`Worker`, output `worker`), `App page`
  (`website`). No relation.

# Inside an App

## js-left-out

One package `.` with `"dependencies": { "react": "^19.0.0" }`. Each file is
free, except `src/main.ts`: `import "./routes.gen";` ·
`import { plan } from "../scripts/plan";` · `import "./old.min.js";`.

| File | Result |
| --- | --- |
| `src/main.ts` | kept |
| `src/routes.gen.ts`, `scripts/plan.ts` | kept: the App imports them |
| `src/other.gen.ts` | `generated` |
| `scripts/move.ts`, `src/db/migrations/001.ts` | `scripts` |
| `src/scripts/menu.ts`, `src/build/plan.ts` | kept |
| `src/main.test.ts`, `test/a.ts`, `e2e/b.ts` | `tests` |
| `src/Button.stories.tsx` | `stories` |
| `src/types.d.ts` | `types` |
| `src/old.min.js`, `src/table.js` (one line of 6 000 bytes) | `minified` |
| `build/main.js`, `dist/main.js` | `built` |
| `vite.config.ts` | `configuration` |
| `vendor/lib.js` | `third-party` |

- **Entry:** `imports of a file that the map leaves out`, for
  `src/main.ts` line 3.

## js-one-time-helper

| File | Text |
| --- | --- |
| `package.json` | `{ "name": "shop", "dependencies": { "next": "^16.0.0" } }` |
| `scripts/send.ts` | `import { text } from "../lib/march-mail";` · `import { send } from "../lib/mail";` |
| `lib/march-mail.ts` | `import { sign } from "./sign";` |
| `lib/sign.ts`, `lib/mail.ts`, `lib/alone.ts` | free |
| `lib/only-tested.ts`, `lib/only-tested.test.ts` | free; the test imports the file |
| `app/page.tsx` | `import { send } from "../lib/mail";` |

- **Parts:** `App .`, `app/`, `app/page.tsx`, `lib/`, `lib/mail.ts`,
  `lib/alone.ts`, `lib/only-tested.ts`.
- **Left out:** `helpers` 2 (`march-mail.ts`, and `sign.ts` through it),
  `scripts` 1, `tests` 1.

## js-folders

One package in `web` with `index.html`, `src/app/index.ts`
(`// Starts the shop.` · (empty) · `import { cart } from "./cart";`),
`src/app/cart.ts`, `src/app/[slug]/page.tsx`
(`import { start } from "..";`), `src/app/cart.css`, `src/img/logo.svg`.

- **Parts:** `App web`, `web/src/` (its only content is `web/src/app/`),
  `web/src/app/` (description `Starts the shop.`, `code`
  `web/src/app/index.ts`, files `cart.css`), `web/src/app/index.ts`,
  `web/src/app/cart.ts`, `web/src/app/[slug]/`,
  `web/src/app/[slug]/page.tsx`. No part for `src/img`; `web/src/` owns
  the picture.
- **Uses:** `index.ts` → `cart.ts`; `page.tsx` → `index.ts`.

## js-descriptions

One package; each file is in `src/`.

| File | Text | Description |
| --- | --- | --- |
| `a.ts` | `// Reads the cart.` · `// Then it stops.` · `import "./b";` | `Reads the cart.` |
| `b.ts` | `/** Adds two numbers. */` · `export const add = 1;` | none: it is the text of `add` |
| `c.ts` | `/** Adds two numbers. */` · (empty) · `export const add = 1;` | `Adds two numbers.` |
| `d.tsx` | `"use client";` · (empty) · `// The form of an order.` · (empty) · `export const d = 1;` | `The form of an order.` |
| `e.js` | `#!/usr/bin/env node` · `/* eslint-disable */` · `// SPDX-License-Identifier: MIT` · (empty) · `// Prints a list.` · `import "./c";` | `Prints a list.` |
| `f.ts` | `/**` · ` * @file Keeps the prices.` · ` * @author A person` · ` */` · `export const f = 1;` | `Keeps the prices.` |

# Imports

## js-imports

One package `.` with `"dependencies": { "react": "^19.0.0" }`. `src/a.ts`:

| Line | Text | Result |
| --- | --- | --- |
| 1 | `import { b } from "./b.js";` | → `src/b.ts` |
| 2 | `import "./c";` | → `src/c/index.ts` |
| 3 | `export * from "./d";` | → `src/d.tsx` |
| 4 | `import type { E } from "./e";` | → `src/e.ts` |
| 5 | `const f = require("./f.cjs");` | → `src/f.cjs` |
| 6 | `const g = () => import("./g");` | → `src/g.ts` |
| 7 | `import "./b";` | no new relation: line 1 is lower |
| 8 | `import "./style.css"; import data from "./data.json";` | none, no entry |
| 9 | `import React from "react"; import fs from "node:fs"; import path from "path";` | none, no entry |
| 10 | `import "./gone";` | entry: `… does not hold` |
| 11 | `import x from "host-kit"; import y from "host-kit/y";` | one entry: `… no package.json declares` |
| 12 | `import "../../../outside";` | entry: `imports that leave the repository` |
| 13 | `import(name); import("./" + name); import(x13);` | one entry: `… not a fixed text`, line 13 |
| 14 | `const text = 'import "./no"'; // import "./no"` | none |
| 15 | `import "./types";` | none, no entry: only `src/types.d.ts` is there |

`src/b.ts` has `import "./a";`: a cycle, so also `src/b.ts` → `src/a.ts`.

## js-tsconfig-paths

| File | Text |
| --- | --- |
| `package.json` | `{ "name": "shop", "dependencies": { "react": "^19.0.0" } }` |
| `tsconfig.json` | `{ "files": [], "references": [{ "path": "./tsconfig.node.json" }, { "path": "./tsconfig.app.json" }] }` |
| `tsconfig.node.json` | `{}` |
| `tsconfig.app.json` | `{ "extends": "./config/base" }` |
| `config/base.json` | `{ "compilerOptions": { "paths": { "@/*": ["../src/*"], "@/ui/*": ["../none/*", "../src/ui-kit/*"], "money": ["../src/money.ts"] } } }` |
| `src/main.ts` | `import "@/cart";` · `import "@/ui/Button";` · `import "money";` · `import "@/gone";` |
| `src/cart.ts`, `src/ui-kit/Button.tsx`, `src/money.ts` | free |
| `old/jsconfig.json` | `{ "extends": "./jsconfig.json", "compilerOptions": { "baseUrl": "." } }` |
| `old/a.js` | `import "deep/b";` |
| `old/deep/b.js` | free |

- **Uses:** `src/main.ts` → `src/cart.ts`, `src/ui-kit/Button.tsx`,
  `src/money.ts`; `old/a.js` → `old/deep/b.js` (the loop of `extends`
  stops).
- **Entry:** `… does not hold`, for `src/main.ts` line 4.

## js-package-names

`package.json` of the root App `shop` has `"dependencies": { "a": "1" }` and
`"imports": { "#db": { "node": "./src/db.ts", "default": null } }`.
`packages/a/package.json`: `{ "name": "a", "main": "./lib/main.js" }` with
`lib/main.js` and `lib/more.js`. `packages/x/package.json` and
`packages/y/package.json` both have `"name": "twin"` and `"main": "./i.js"`,
and an `i.js`.
`src/main.ts`: `import "#db";` · `import "a";` · `import "a/lib/more";` ·
`import "twin";` · `import "shop/src/db";`.

- **Uses:** `src/main.ts` → `src/db.ts` (line 1; line 5 gives the same
  pair), `packages/a/lib/main.js`, `packages/a/lib/more.js`. `App .` →
  `App packages/a`, `package-dependency`.
- **Entry:** `imports of a package name that two packages of the repository
  have`, line 4.

# Errors and safety

## js-read-in-part

| File | Text | Uses |
| --- | --- | --- |
| `src/new.ts` | `import "./a";` · `export type * from "./b";` · `import "./c";` | `a.ts`, `b.ts`, `c.ts` |
| `src/half.ts` | `import "./a";` · `export function f( { return g(b }` · `const c = require("./c");` | `a.ts` |
| `src/flow.js` | `// @flow` · `import type { A } from "./a";` · `export const f = (a: string): A => a;` | `a.ts`; no entry |
| `src/latin.js` | a byte that is not UTF-8 | none |

- **Entries:** `… reads only in part` for `half.ts` and `new.ts`; `files too
  large or too deeply nested to read` for `latin.js`.

## js-hostile-configuration

`packages/bad/package.json` (`{ "name": {{name}} }`) with `index.js`;
`packages/deep/package.json` (2 000 open lists) with `index.js`;
`templates/new/package.json` with `dependencies` and `index.js`;
`good/package.json` with `"main": "../../../etc/x.js"` and `good/a.ts`;
`good/tsconfig.json` with `"extends": "../../outside.json"`.

- **Parts:** `App good` and `good/a.ts` only. The tool does not stop.
- **Entries:** `configuration files of JavaScript that cannot be read` for
  the two first files; `… outside a package and a website` for
  `packages/bad/index.js` and `templates/new/index.js`, one for each folder
  of the root.

## js-component-files

`package.json` (`astro` in `dependencies`), `astro.config.mjs`,
`src/pages/index.astro`, `src/Menu.vue`; and `lib/package.json` (`"main":
"a.ts"`), `lib/a.ts` (`import "../src/Menu.vue";`).

- **Parts:** `App .` (`Astro website`, with nothing inside), `App lib`,
  `lib/a.ts`. The map names `Astro: 1 file` and `Vue: 1 file`.
- **Entry:** `imports in Vue, Svelte and Astro files`, place null. No
  relation.

## js-words

One package for each row of "The word" and for each pair of outputs of
[19a](/spec/19a-js-reader.md), with one tag of the list in each. The
package `plugin` names `next` only in `peerDependencies` and
`devDependencies`, and is a `library` (D237).

# With another reader

## mixed-worker-website

| File | Text |
| --- | --- |
| `Cargo.toml` and `crates/shop-worker/` | a crate `shop-worker` with a normal dependency on `worker` |
| `wrangler.jsonc` | line 2 `"main": "crates/shop-worker/build/index.js",` line 4 `"assets": {` line 5 `"directory": "web/dist"` |
| `package.json` | only `devDependencies` (`wrangler`) |
| `web/package.json`, `web/vite.config.ts`, `web/index.html`, `web/src/main.ts` | a website as in `js-one-package` |

- **Uses:** `crate:shop-worker` → `js-app:web`, `served-folder`, exact,
  `wrangler.jsonc` line 5, name `web/dist`.

## mixed-worker-website-cases

One folder for each other row of the table "Examples" of
[19d](/spec/19d-served-website.md), and one Wrangler file that serves
`out/`, which no website holds: the entry `folders that a Worker serves
and no website of the map holds`.

The row with two websites is binding in this form: `wrangler.jsonc` in the
folder `two/` serves `dist`, which is not in the tree; `two/` and
`two/admin/` each have a `package.json`, a `vite.config.ts`, an `index.html`
and `src/main.ts`; the crate is `two/crates/api`.

- **Uses:** the crate → `js-app:two`, `served-folder-above`, approximate, so
  the line is dashed. No relation to `js-app:two/admin`.
- **`bundle/`**: a Worker that makes its pages itself, with a package that
  has `vite.config.ts` and no `index.html`. The package is a `Vite website`,
  and the line goes to it (D238).
- The same folder with a file `dist/index.html` in the tree would give
  `served-folder`, exact. A unit test of the join checks it.

## mixed-same-folder

`Cargo.toml` (a package), `package.json` (`react` in `dependencies`),
`index.html`, `src/main.rs`, `src/main.ts`, `src/style.css`, all in the root
folder.

- **Parts:** the crate and `js-app:.`, both on level 1; `src/`,
  `src/main.ts`. The map of the crate is the same as with no JavaScript
  reader: it owns `src/style.css` by the order of ownership.

# Checks with no example

- **The limits:** tests that make their files: 4 MiB and one byte; 500 001
  tokens; 10 001 imports; 1 001 patterns; a chain of 17 `extends`; a child
  that stops. The count of tokens is never lower than the leaves of the
  tree, on random texts with templates, regular expressions and JSX.
- **No command:** the tests run with a `PATH` that has no `node`, and with a
  `next.config.js` and an `.npmrc` that would write a file if a program ran
  them.
- **The speed:** 250 and 1 000 made-up files with 5 imports each, in turns on
  the same machine (D800): the work may not grow much faster than the files,
  and not above its usual share of the work of all languages. The goal of 1 second is measured in the
  release build ([19a](/spec/19a-js-reader.md), "The speed"). The test
  runs alone, in the test binary of the speed tests
  ([16b](/spec/16b-tests-release.md), "The speed tests", D495).

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D77 | The whole file |
| D220 to D229 | The examples of each rule |

# Related

- [The TypeScript and JavaScript reader](/spec/19a-js-reader.md)
- [The parts inside an App](/spec/19b-js-inside.md)
- [The imports](/spec/19c-js-imports.md)
- [The website that a Worker serves](/spec/19d-served-website.md)
- [Example repositories](/spec/03b-example-repositories.md)
- [The smaller examples](/spec/03d-small-examples.md)
