---
type: Spec
title: "ikarita spec — the TypeScript and JavaScript reader: the imports"
description: "Which imports of TypeScript and JavaScript make a relation, how the reader finds the file of a module name (relative paths, tsconfig paths, package names, exports), and how it counts each import that it cannot resolve."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-23T17:31:23+09:00" }
---

This file is the third of five files on the TypeScript and JavaScript
reader. [The first file](/spec/19a-js-reader.md) gives the Apps, and
[the second](/spec/19b-js-inside.md) the kept files. An example for each
rule is in [the examples](/spec/19e-js-examples.md).

# The facts

| Fact | From → to | Exact | Place |
| --- | --- | --- | --- |
| `import` | file → file; file → App when only the package is known | yes | the line of the statement or the call |
| `package-dependency` | App → App | yes | the `package.json` of the first App, the line of the key |

**Each relation of this file is exact, so each line from an import or from a
`package.json` is solid** (D48).
Reason: a module name either names one file of the repository by the rules
below, or it does not. The reader never guesses, so no import gives a dashed line. (The line from a
Worker to its website can be dashed: [19d](/spec/19d-served-website.md).)
An import that it cannot resolve is an entry, not a line.

**`package-dependency`**: for each App A and each name in its
`dependencies`, `optionalDependencies` or `peerDependencies` that is the
name of exactly one App B. A name in `devDependencies` gives no fact (as a
dev dependency of Cargo, D35); an import in the code still gives one.

For one `from`, one `to`, one fact and one file, the reader gives the fact
with the lowest line. A file that imports itself, and an import from an
App to itself by its name that finds no file, give nothing (D132).
**Cycles** are normal in JavaScript: A → B and B → A are two relations, and
the resolution of one import never follows another import.

# The imports that count

| Form | Example |
| --- | --- |
| `import`, with or with no names | `import { a } from "./a"`, `import "./setup"` |
| `export … from` | `export * from "./a"` |
| `import … = require` | `import a = require("./a")` |
| `require` with a fixed text | `const a = require("./a")` |
| `import()` with a fixed text | `const Page = lazy(() => import("./Page"))` |

- They count at any place in the file, also in a function.
- A **fixed text** is a string, or a template with no `${}`. Another
  argument gives the entry `imports whose module is not a fixed text`.
- `require` counts when it is called by this name. The reader does not
  check that a local function has the same name.
- `new URL("./x", import.meta.url)` and `import.meta.glob` give no
  relation in this release, and an entry.
- A type inside a type (`import("./a").A`) does not count.

**`import type` counts**, as each other import (D224). Reasons: a change of
the type can break the file that imports it, and this is what the impact
view shows; a `use` of a type in Rust and an import of a type in Go count
too; and the same import with no word `type` is also removed by the
compiler, so a difference would depend on the style of the code. In the
test, 764 of 7 600 relations between files come from a type import, and no
line between two Apps exists only because of one.

# How a module name finds a file

Let F be the file, D its folder, and N the module name, without the part
from the first `?` (`./logo.svg?raw` is `./logo.svg`). The first step that
applies decides.

1. **A relative name** (`.`, `..`, or a start with `./` or `../`): the path
   from D. Find the file ("The file of a path"). No file: the entry
   `imports of a file that the repository does not hold`.
2. **An address or a system module:** a name with `://`, or that starts with
   `node:`, `bun:`, `cloudflare:`, `npm:`, `jsr:`, `data:`, `virtual:` or
   `astro:`. No relation, no entry. One exception: `astro:content` is the
   file of the content collections of the website
   ([28a](/spec/28a-content-and-static-folders.md), D542).
3. **A name that starts with `/`:** the path from the App folder, then from
   its `public/`. In a plain website and in a script that a page loads, the
   App folder is the root of the site. No file: the same entry as step 1.
4. **A name that starts with `#`:** the key of `imports` in the nearest
   `package.json` above F ("Exports and imports").
5. **The paths of `tsconfig.json`** ("The paths of tsconfig").
6. **A package of the repository:** N is a package name, or a package name
   and `/` and a sub-path. A package name has one segment, or two when it
   starts with `@`. When exactly one App has this `name`: "A package of the
   repository". When two have it: the entry `imports of a package name that
   two packages of the repository have`.
7. **A third-party package:** Node.js has a module with this name (a fixed
   list: `fs`, `path`, `crypto`, …), or a `package.json` of D or of a folder
   above it names the package, or `@types/<name>`, in one of the four lists
   of dependencies. No relation, no entry.
8. **Else:** when a pattern of step 5 matched N, the entry of step 1. When
   none matched, the entry `imports of a name that no package.json
   declares`. It has one place for each name, because a host program often
   gives such a module to each file.

## The file of a path

P is a path from the root of the repository. The first that is in the list:

1. P ends in `.js`: the same path with `.ts`, `.tsx`, `.d.ts`; `.jsx`:
   `.tsx`, `.d.ts`; `.mjs`: `.mts`, `.d.mts`; `.cjs`: `.cts`, `.d.cts`.
   TypeScript code writes `./cart.js` for the file `cart.ts`.
2. P itself.
3. P with `.ts`, `.tsx`, `.d.ts`, `.mts`, `.cts`, `.js`, `.jsx`, `.mjs`,
   `.cjs`, `.json`, in this order.
4. P is a folder: its index file, in the order of `19b`, with
   `index.d.ts` after `index.tsx`. After each of these tries, two last
   tries: `<path>.vue`, then `<path>/index.vue` (D380: Vue CLI and Nuxt 2
   find them). After `paths` of `tsconfig.json` gives no match, the fixed
   aliases of a framework apply (25a, "The aliases of frameworks"; D381).

What the file gives:

| The file | Result |
| --- | --- |
| a kept code file | the relation |
| a left-out code file | no relation; the entry `imports of a file that the map leaves out`. No entry for a file of types only (`.d.ts`) |
| a kept component file (`.vue`, `.svelte`, `.astro`) | the relation, as for a code file (25a, D380) |
| CSS, JSON, a picture, each other file | no relation, no entry: it is no code |

## The paths of tsconfig

1. The **configuration of F** is in D or in the nearest folder above it that
   has one: its `tsconfig.json`, else its `jsconfig.json`. The reader does
   not evaluate `include`, `exclude` or `files`.
2. `extends` is a text or a list. A relative name is a path from the folder
   of the configuration, with or without `.json`. A name of a package of
   the repository (`@shop/tsconfig/base.json`) is a file in that package.
   Another package is not in the tree and is ignored. A later file of the
   list wins over an earlier one, and the configuration wins over both.
   `paths` is replaced as a whole.
3. Each path is relative to the file that declares it. `${configDir}` is
   the folder of the configuration of step 1.
4. When the result has no `paths` and no `baseUrl`, the reader looks at its
   `references`, in their order, and takes the first one in the same folder
   that has one of them. A new Vite project keeps its paths in
   `tsconfig.app.json`.
5. In `paths`, an exact key wins; else the pattern with the longest text
   before its `*`. Try each target in order: from `baseUrl`, or from the
   folder of the file that declares `paths`.
6. Then, with a `baseUrl`, try N as a path from it.

An alias that is only in `vite.config.ts` or in a tool of a bundler is
code, so the reader does not know it. Such an import is in the entries.

## A package of the repository

The App B has the name; S is the sub-path, or nothing.

1. Take the targets: with `exports`, those of the key `.` or `./S`; with no
   `exports`, `source`, `types`, `module`, `main` for no S, else the path S.
   With no `exports` and no such key, the folder of B.
2. The first target that finds a file that is not left out: the relation
   goes to it.
3. The targets are often built files that are not in the tree
   (`./dist/index.js`). When the configuration of TypeScript in the folder
   of B has an `outDir` that contains the target, replace `outDir` by
   `rootDir` (with no `rootDir`: by `src` of B when it is there, else by the
   folder of B) and find the file again. A target that ends in `.d.ts`
   counts as `.js` here, so `dist/next.d.ts` gives `src/next.ts`. These are the folders that TypeScript itself uses, so this
   is no guess.
4. Else the relation goes to the App B.

### Exports and imports

`exports` and `imports` are a text, a list, or an object. An object with
keys that start with `.` or `#` holds the sub-paths. Another object holds
conditions: the reader takes the targets of all its conditions, in this
order: `source`, `types`, `import`, `module`, `browser`, `worker`, `node`,
`require`, `default`, then the others in byte order. A key with one `*`
matches as in Node.js: the longest text before the `*` wins. A value `null`
gives no target.

A sub-path that `exports` does not have gives the App, because the package
name is still right.

# How complete the result is

The rules were tried on 30 real repositories with 2 663 kept files and
10 147 imports:

| Result | Imports | Share |
| --- | --- | --- |
| a kept file | 7 600 | 74.9 % |
| third party, or a module of the system | 1 756 | 17.3 % |
| CSS, JSON, pictures | 279 | 2.7 % |
| a name that no `package.json` declares | 457 | 4.5 % |
| a file that the repository does not hold | 47 | 0.5 % |
| a file that is left out | 8 | 0.1 % |

380 of the 457 are three names that a host program gives to its plugins.
The others are names of an import map of Rails: since the Ruby
release C, the reader reads `config/importmap.rb` and finds them (27e,
D420, D474). The 47 are files that a
build makes, for example a package of WebAssembly, and copies of code of
another project.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D28, D45, D48 | The facts |
| D46 | How a module name finds a file |
| D132 | The facts |
| D224 | The facts; The imports that count |

# Related

- [The TypeScript and JavaScript reader](/spec/19a-js-reader.md)
- [The parts inside an App](/spec/19b-js-inside.md)
- [The examples](/spec/19e-js-examples.md)
- [The content of a part](/spec/02b-part-content.md)
