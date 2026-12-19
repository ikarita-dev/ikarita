---
type: Spec
title: "ikarita spec 25b — component files: the words Vue app and Svelte app, the pages of Nuxt, data, examples and tests"
description: "What 0.1.0-alpha.12 adds after the component files of 25a: the words Vue app and Svelte app, the pages of Nuxt 2, 3 and 4 with their route paths, what stays out, the data and the committed map, the example repositories, the tests, the order of work, size and speed, the open questions with the answers of the lead, and the proposed decision rows D376 to D387. The second of two files on 0.1.0-alpha.12."
tags: [ikarita, spec, alpha-12]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-20T01:49:01+09:00" }
---

This file is the second of two files on `0.1.0-alpha.12`.
[25a](/spec/25a-component-files.md) says how the reader reads a component
file. The server routes of Nuxt, the calls lines of Nuxt and the copies
of libraries (issue 11) come in `0.1.0-alpha.13`
([26a](/spec/26a-nuxt-routes-calls-copies.md)).

# The words Vue app and Svelte app

**(D383)** Two rows join the table "The word" of 19a, directly after the
row `Vite website`:

| Sign | Word |
| --- | --- |
| names `vue`, and the App holds a `.vue` file | `Vue app` |
| names `svelte`, and the App holds a `.svelte` file | `Svelte app` |

- "Names" has the rule of D237: in a package with `main`, `module` or
  `exports`, only `dependencies` and `optionalDependencies` count. So a
  library of Vue components stays a `library`.
- The reason: a Vue CLI app (`vue.config.js`, `public/index.html`) and a
  Laravel app with Vue (`vite.config.js` with no `index.html`) get the
  word `Node.js program` today. A Vite app with Vue keeps `Vite website`,
  because its row comes first.
- Both words end in `app`, so both get the output `website` (19a), and
  `public/` is their static folder (D333).

# The pages of Nuxt

**(D384)** A new pattern of the reader `js` (03c, 22c):

| Identifier | Gives | App word | Files |
| --- | --- | --- | --- |
| `nuxt-page` | `page` | `Nuxt app` | each `.vue`, `.js`, `.jsx`, `.ts`, `.tsx` file under the pages folder |

## The source folder

Nuxt 2 and 3 keep `pages/`, `components/` and `layouts/` in the App
folder; Nuxt 4 keeps them in `app/`. The reader does not read `srcDir` of
`nuxt.config.*` (it is code).

- **The source folder** is the App folder, except when the App folder
  has none of `pages/`, `components/`, `layouts/` and `app.vue`, and
  `app/` (else `src/`) has one of them. Then it is that folder.
- **The pages folder** is `pages/` in the source folder.

This is approximate in one case: a `srcDir` that names another folder.
Then the map has no Nuxt page, and the general entry `entry points of
frameworks with no pattern` (D106) stays true.

## The route path

The route path follows 22c: the path of the file below the pages folder,
without its last extension, with `/` before it, and a last segment
`index` left out. **Each segment stays as the code writes it** (D313), so
Nuxt 2 and Nuxt 3 need no version rule:

| File | Nuxt 2 meaning | Nuxt 3 and 4 meaning | Item |
| --- | --- | --- | --- |
| `pages/index.vue` | `/` | `/` | `/` |
| `pages/users/_id.vue` | dynamic `id` | the text `_id` | `/users/_id` |
| `pages/users/[id].vue` | the text `[id]` | dynamic `id` | `/users/[id]` |
| `pages/docs/[...slug].vue`, `pages/_.vue` | | catch-all | `/docs/[...slug]`, `/_` |
| `pages/[[lang]]/about.vue` | | optional | `/[[lang]]/about` |
| `pages/(admin)/settings.vue` | | a group (Nuxt 3.13 and later) | `/settings` |
| `pages/-draft.vue`, `pages/-old/a.vue` | ignored (prefix `-`) | ignored | none |
| `pages/parent.vue`, `pages/parent/child.vue` | a parent and a child | the same | `/parent`, `/parent/child` |

- `.nuxtignore` and `ignorePrefix` are not read.
- **The owner** of a page item is the part of its file: the component
  file part (25a). The owner of an `astro-page` and a `sveltekit-page`
  item was the folder (22c), because `.astro` and `.svelte` files were
  no parts. Now it is the file part. An `.md` and `.mdx` page keeps its
  folder owner.

## The calls of a website in component files

The rules of 22a and 22c apply to the scripts with no change: a
`+page.svelte` with `fetch("/api/items")` gets its line to `+server.ts`.
A Nuxt app is no server yet (22c, case 3), so a `$fetch("/api/…")` in a
Nuxt file gives the entry of 22c. The Nuxt names and server routes come
in `0.1.0-alpha.13` (26a).

# What stays out

**(D385)**

| What | Why | What the map says |
| --- | --- | --- |
| The template of a component (the markup, Pug) | Its relations are names, and auto-import and global registration make a name a guess (issue 12). The imports of the script give the relations of `<script setup>`, Svelte and Astro. | the general entry `components that a template uses with no import line` |
| The components, composables and utilities that a framework imports with no import line | Nuxt (`components/`, `composables/`, `utils/`), `unplugin-vue-components`, `unplugin-auto-import`: a call by name, with no proof | the entry `components and functions that the framework imports with no import line`, for each App with the word `Nuxt app` or that names one of the two packages, at its `package.json` |
| Addresses and paths in a template (`href`, `src`, `action`) | D301: HTML is text for a person | nothing |
| Vue Router routes in code, `srcDir`, aliases in `vite.config.ts` | code, never run (19a) | the entries of today |

A component that only a Nuxt template uses is a box with no line in. The
entry says why.

# The data

**(D386)**

- **The map data keeps format 4, and the snapshot keeps version 7:** the
  words, the pattern and the entries are open texts (D214, 03c).
- **The page and the local server:** only the field `above` (25a), about
  150 bytes; alpha.10 leaves about 2 000 bytes under 180 000 (D336).
- **The parse child:** the reply gets the line of a block that is not
  read, the HTML comment description and `above`; the request does not
  change (the child chooses by the extension).

## The committed map

At the first `ikarita map` after the update, a repository with component
files gets a diff in `docs/ikarita/`, on purpose (as D285 and D316):

a page for each kept component file and new import lines; no Vue,
Svelte and Astro lines in `Languages that the map cannot read`; the
entries change (25a, "What stays out"); the SvelteKit and Astro page
items move to the page of their file; Nuxt pages; the words `Vue app`
and `Svelte app`; `calls` lines and the entry of 22c from component
files. The README of ikarita and the CHANGELOG say so.

# The example repositories

All are made up and public, in `testdata/examples/`, in the form of 19e.
Each has its expected map, places, impact and committed map.

**js-vue-vite.** A Vite app with Vue 3: `package.json` (`vue`, devDeps
`vite`, `@vitejs/plugin-vue`), `index.html` with `<script type="module"
src="/src/main.ts">`, `vite.config.ts`, `tsconfig.json` with
`references` to `tsconfig.app.json`, which has `"paths": { "@/*":
["./src/*"] }`. Files: `src/main.ts` (`import App from "./App.vue";` ·
`import { router } from "./router";`); `src/App.vue` (`<template><RouterView
/></template>` · `<script setup lang="ts">` · `// The frame of each screen:
the bar and the view of the route.` · (empty) · `import TopBar from
"@/components/TopBar.vue";` · `</script>`); `src/router/index.ts` (a lazy
`import("../views/Home.vue")`); `src/views/Home.vue` (a template of 20
lines with `<template v-if>`, then a `<script>` with `export default`,
then a `<script setup lang="ts">` that imports `../components/CartList.vue`
and `@/api/cart`); `src/components/Badge.vue` (`<!-- A small round count
on an icon. -->` · a template only); `src/components/Legacy.vue`
(`<script lang="coffee">`); `src/api/cart.ts` (`fetch("/api/cart")`).
Expected: the word `Vite website`; each import above as a relation with
its line; the descriptions of `App.vue` and `Badge.vue`; the language
entry at `Legacy.vue` line 1; the entry of 22c for the call.

**js-nuxt-2.** Nuxt 2 with TypeScript: `package.json` (`nuxt`
`^2.17.3`), `tsconfig.json` with `"paths": { "~/*": ["./*"] }`. Files:
`pages/index.vue` (`import UserCard from "~/components/UserCard";`, no
extension), `pages/users/_id.vue`, `pages/users/index.vue`,
`pages/_.vue`, `pages/-draft.vue`, `components/UserCard.vue`,
`layouts/default.vue` (a template only). No server route and no call.
Expected: page items `/`, `/users/_id`, `/users`, `/_`; none for
`-draft.vue`; `pages/index.vue` → `components/UserCard.vue`; the
auto-import entry at `package.json`.

**js-nuxt-4.** Nuxt 4: `package.json` (`nuxt` `^4.1.0`), `tsconfig.json`
with only `{ "extends": "./.nuxt/tsconfig.json" }` (not in the tree).
Files: `app/app.vue` (a template only), `app/pages/index.vue`,
`app/pages/(admin)/settings.vue`, `app/pages/[...slug].vue`,
`app/pages/orders/[id].vue` (`import { useRoute } from "#imports";` ·
`import OrderLines from "~/components/OrderLines.vue";`),
`app/components/OrderLines.vue`, `app/composables/useCart.ts` (a `//`
description, no importer). No `server/` folder and no call in this
release; 26a adds them for `0.1.0-alpha.13`. Expected: pages `/`,
`/settings`, `/[...slug]`, `/orders/[id]`; `[id].vue` →
`app/components/OrderLines.vue` (by `~/`); no entry for `#imports`; the
auto-import entry; `useCart.ts` is a box with no line in.

**js-svelte-components** (grows `js-pattern-sveltekit`).
`src/routes/+page.svelte`: `<svelte:head><script>window.x = 1;</script></svelte:head>`
· `<script lang="ts">` · `// The start page: the list of items.` ·
`import Counter from "$lib/Counter.svelte";` · `fetch("/api/items");` ·
`</script>` · `<Counter />`. `src/lib/Counter.svelte`: a module script and
an instance script, then `{#if a<b}<p>x</p>{/if}`. Expected:
`+page.svelte` → `src/lib/Counter.svelte` (by `$lib`) and the dashed
line to `src/routes/api/items/+server.ts` (22c); its description; the
nested script is no block; the `sveltekit-page` items are owned by the
files.

**js-astro-components** (grows `js-pattern-astro`).
`src/pages/index.astro`: `---` · `// The home page: the hero and the
latest posts.` · `import Base from "../layouts/Base.astro";` · `---` ·
`<Base />` · `<script>` · `import "../scripts/menu.ts";` · `</script>` ·
`<script type="application/ld+json">{"a":1}</script>`. New:
`src/layouts/Base.astro` (no frontmatter; `<!-- The layout of each page.
-->` on line 1) and `src/scripts/menu.ts`. Expected: two relations, two
descriptions, the JSON script is no block, the item `/` is owned by
`index.astro`.

**js-component-edges.** One App with odd files: a `</script>` in a
string of a Vue template; a block with no end (read in part); `\r\n`
lines; a byte order mark; a `.vue` that is not UTF-8 (refused); a `.vue`
of 5 MB (refused); a minified `.svelte`; `<script src="./logic.ts">` in
Vue; `</template>` in a text of a template; a Pug template; a Vue CLI
app with `@/` and no `paths`; a layout with `laravel-vite-plugin` and
`@/`.

**Changed:** `js-component-files` (two component parts) and `js-words`
(new folders `vue-cli/` and `svelte/` for the two words). A generated
speed fixture (below).

# The tests

- **The scanner** (unit): each row of "The blocks" of 25a; Pug; custom
  blocks; a nested `<script>`; void elements and `/>`; the Astro fence
  (byte order mark, empty lines, spaces, no end); each `type`; `src`;
  comments that hold `<script>`; CRLF.
- **The lines:** an import, a call, an address and a description of each
  kind give the line of the file; a property test: the masked text has
  the length and the line breaks of the file.
- **The language, the part, the imports:** each `lang`; two grammars;
  each word; left-out folders; a loose component file; `.vue` and
  `index.vue` with no extension; each alias, and an alias after `paths`.
- **The description:** the first block; D356; a custom template; the
  HTML comment; a tool comment; `above`; each hook and CI line.
- **Words and Nuxt pages:** each route path row; the source folder; D237.
- **The committed map** of each example; the README entries.
- **Speed** (D387): a generated tree of 1 000 component files of 5 KB
  (one third each of `.vue`, `.svelte` and `.astro`; a template of 3 KB
  and a script of 2 KB each): `ikarita map` in at most 1 second, on the
  computer of the measures of 19a. The test runs alone, in the test
  binary of the speed tests (16b, "The speed tests", D495).

# The order of work

1. The scanner and its unit tests (no change of the map).
2. The parse: masked text, language, limits, reply of the parse child.
3. The part, the words, the core table, the removed entry;
   `js-component-files`, `js-words`, `js-vue-vite`.
4. The imports: component targets, `.vue` with no extension, aliases.
5. Descriptions, `above`, hook and CI lines, `AGENTS.md`, the skill.
6. Nuxt pages; "What stays out"; the Nuxt, Svelte, Astro and edge
   examples.
7. The speed test, the committed map of ikarita, README, CHANGELOG, and
   the rows of 19a, 19b, 19c and 22c.

# Size and speed

**(D387)**

- **The binary:** no new library; a few tens of KB more (approximate),
  on about 12.4 MB (D248). Rust 1.89 (D208) does not change.
- **The page:** about 150 bytes (the field `above`).
- **The speed:** one linear pass of the scanner; the parser reads the
  spaces of a template at about the speed of a read. Estimate, not
  measured: a component file costs the parse of its script plus a read.
  The goal stays D318: 1 000 files in at most 1 second.

# Open questions, with the answer of the lead

The lead took the recommendation on 2026-12-19 for each question.

1. **Word:** `Vue component`, not `Vue file` (the word of the framework).
2. **HTML comment with no script block** (D382, rule 2): yes; else a
   template-only component has no safe place for a description.
3. **The field `above`** (about 150 page bytes): yes; else the preview
   puts a `//` comment above `<script>`, where it is not code.
4. **Lines from a Nuxt auto-import:** not now; a name match is
   approximate. A later release, with an issue.
5. **Nuxt 4 `app/` without `srcDir`:** "The source folder" is enough for
   the defaults; the test report names each Nuxt app with no page item.

# Proposed decision rows

| ID | Date | Decision |
| --- | --- | --- |
| D376 | 2026-12-19 | **The reader reads `.vue`, `.svelte` and `.astro` files with a small block scanner of its own, and gives their script blocks to the TypeScript and JavaScript parser of today; it adds no grammar.** The grammars `tree-sitter-vue-next` 0.1.0, `tree-sitter-svelte-ng` 1.0.2 and `tree-sitter-astro-next` 0.1.1 load in `tree-sitter` 0.26, but each only splits the blocks, adds C code to the parse child, and two have one release by one person; 16d asks for a library only when a small file cannot do the work (`25a`). Proposed by the lead on 2026-12-19, under the owner's "default to your recommendation and keep going"; the owner has not confirmed it. |
| D377 | 2026-12-19 | **The parser gets one text with the bytes of the file, where each byte outside the script blocks is a space and each line break stays;** so each line and byte is the line and byte of the file, and the blocks of one file are one program (`25a`). Proposed by the lead on 2026-12-19, under the owner's "default to your recommendation and keep going"; the owner has not confirmed it. |
| D378 | 2026-12-19 | **The grammar of a block comes from `lang`: `ts` gives TypeScript, `tsx` TSX, none or `js` JavaScript; each Astro block is TypeScript; two grammars in one file give TypeScript; another `lang` is not read and gives the entry `scripts of component files in a language that the map cannot read`** (`25a`). Proposed by the lead on 2026-12-19, under the owner's "default to your recommendation and keep going"; the owner has not confirmed it. |
| D379 | 2026-12-19 | **A kept component file is a part of the kind `js-file`, with the word `Vue component`, `Svelte component` or `Astro component`, and the rules of 19b;** the core drops Vue, Svelte and Astro from the languages that no reader reads, and the entry `imports in Vue, Svelte and Astro files` goes away (`25a`). Proposed by the lead on 2026-12-19, under the owner's "default to your recommendation and keep going"; the owner has not confirmed it. |
| D380 | 2026-12-19 | **An import that finds a component file is an exact relation, and a path with no extension also tries `<path>.vue` and `<path>/index.vue`, after each try of today** (Vue CLI and Nuxt 2 find them; no other file can be meant) (`25a`). Proposed by the lead on 2026-12-19, under the owner's "default to your recommendation and keep going"; the owner has not confirmed it. |
| D381 | 2026-12-19 | **After `paths` of `tsconfig.json` gives no match, the reader applies the fixed aliases of a framework:** Nuxt `~`, `@`, `~~`, `@@` and its `#` modules; SvelteKit `$lib`, `$app`, `$env`, `$service-worker`; `@/` to `src/` with `@vue/cli-service` and to `resources/js/` with `laravel-vite-plugin`. A changed default in code is not read (`25a`). Proposed by the lead on 2026-12-19, under the owner's "default to your recommendation and keep going"; the owner has not confirmed it. |
| D382 | 2026-12-19 | **The description of a component file is the file comment of its first script block (Astro: the frontmatter), by 19b, D356 and D353; else an HTML comment that is the first thing in the file.** The preview of the template view gets the field `above` (about 150 bytes of the page); the hook and CI lines name the script block; the skill says where to write it (`25a`). Proposed by the lead on 2026-12-19, under the owner's "default to your recommendation and keep going"; the owner has not confirmed it. |
| D383 | 2026-12-19 | **The words `Vue app` and `Svelte app` come after `Vite website`, for an App that names `vue` or `svelte` and holds such a file;** a Vue CLI app and a Laravel app with Vue were a `Node.js program`. Both have the output `website` and the static folder `public/` (`25b`). Proposed by the lead on 2026-12-19, under the owner's "default to your recommendation and keep going"; the owner has not confirmed it. |
| D384 | 2026-12-19 | **The pattern `nuxt-page` lists each file of the pages folder of a Nuxt app as a page, with its route path as the code writes it (`/users/_id`, `/users/[id]`);** the source folder is the App folder, or `app/` or `src/` when only that folder has `pages/`, `components/`, `layouts/` or `app.vue`; a group leaves the path; a name with `-` first gives no item. The page items of Astro and SvelteKit are now owned by their file part (`25b`). Proposed by the lead on 2026-12-19, under the owner's "default to your recommendation and keep going"; the owner has not confirmed it. |
| D385 | 2026-12-19 | **The template of a component and the names that a framework imports with no import line are not read;** the map says so with the general entry `components that a template uses with no import line`, and with the entry `components and functions that the framework imports with no import line` for each Nuxt app or App with `unplugin-vue-components` or `unplugin-auto-import` (`25b`). Proposed by the lead on 2026-12-19, under the owner's "default to your recommendation and keep going"; the owner has not confirmed it. |
| D386 | 2026-12-19 | **The map data stays format 4 and the snapshot version 7; the committed map changes on purpose** (component pages, imports, page owners, Nuxt pages, words, entries; Vue, Svelte and Astro leave `Languages that the map cannot read`) (`25b`). Proposed by the lead on 2026-12-19, under the owner's "default to your recommendation and keep going"; the owner has not confirmed it. |
| D387 | 2026-12-19 | **The readers stay fast: 1 000 component files of 5 KB in at most 1 second for `ikarita map`, as D318; no new library, Rust 1.89 stays** (`25b`). Proposed by the lead on 2026-12-19, under the owner's "default to your recommendation and keep going"; the owner has not confirmed it. |

# As built

The build of 2026-12-19 follows this file, with the departures of D397
(the fields `above`, `from` and `form` of the preview) and D398 (the
other points). Measures: 1 000 component files of about 4.7 KB give
their map in 0.33 s with the release build; the template view has
17 013 bytes (16 141 before).

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D383 | The words Vue app and Svelte app |
| D384 | The pages of Nuxt |
| D385 | What stays out |
| D386 | The data |
| D387 | Size and speed; The tests |

# Related

- [Component files](/spec/25a-component-files.md), [Nuxt server routes, calls and copies (alpha.13)](/spec/26a-nuxt-routes-calls-copies.md)
- [Pages and routes](/spec/22c-website-api-pages.md), [the reader](/spec/19a-js-reader.md), [its examples](/spec/19e-js-examples.md)
