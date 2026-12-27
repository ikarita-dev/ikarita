---
type: Part
title: "crate ikarita-reader-js"
description: "The TypeScript and JavaScript reader: the Apps, their folders and files, and the imports of a repository."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `ikarita-reader-js`

# crate `ikarita-reader-js`

- Kind: crate
- Output: library
- Code: [`crates/reader-js/src/lib.rs`](../../../crates/reader-js/src/lib.rs)

## What it does

The `description` in `Cargo.toml`: The TypeScript and JavaScript reader: the Apps, their folders and files, and the imports of a repository.

The doc comment:

> The TypeScript and JavaScript reader (19a to 19e; D213, D220 to
> D229).
>
> It finds the Apps of a repository (packages, Worker projects, plain
> websites and programs) from `package.json`, the Wrangler files and the
> names of files, parses each code file with tree-sitter in the parse
> child, follows each import to one file or counts it honestly, and gives
> the Apps, their folders and their kept files with the relations between
> them. It runs no code of the repository, installs nothing, builds
> nothing and uses no network.

## Entry points and pages

None.

## Uses

- [crate `ikarita-jsonc`](ikarita-jsonc.md) · exact · Cargo dependency, and 5 relations of parts inside · [`crates/reader-js/Cargo.toml:11`](../../../crates/reader-js/Cargo.toml#L11)
- [crate `ikarita-model`](ikarita-model.md) · exact · Cargo dependency, `use` line, path in the code, and 39 relations of parts inside · [`crates/reader-js/Cargo.toml:12`](../../../crates/reader-js/Cargo.toml#L12)

Indirect: 1 more part, through the parts above.

## Used by

- [crate `ikarita`](ikarita.md) · exact · Cargo dependency, and 1 relation of a part inside · [`Cargo.toml:83`](../../../Cargo.toml#L83)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita("crate ikarita · library, binary")
  crate__ikarita_jsonc("crate ikarita-jsonc · library")
  crate__ikarita_model("crate ikarita-model · library")
  crate__ikarita_reader_js("crate ikarita-reader-js · library"):::this
  crate__ikarita --> crate__ikarita_reader_js
  crate__ikarita_reader_js --> crate__ikarita_jsonc
  crate__ikarita_reader_js --> crate__ikarita_model
  classDef this stroke-width:3px
```

## Inside

This part has 55 parts inside, 2 related parts outside and 256 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-js::comments`](ikarita-reader-js/comments.md) · The comments of a TypeScript or JavaScript file and of a component file (29a, D595), from the tree of its parse. · uses 3, used by 0
- [module `ikarita-reader-js::exact`](ikarita-reader-js/exact.md) · The lists of the facts with no spare room. · uses 0, used by 0
- [module `ikarita-reader-js::facts`](ikarita-reader-js/facts.md) · The facts of a run (19a to 19c): the parts, the relations of the imports and of the `package.json` files, the files that are not owned, and what the map did not look for. · uses 22, used by 0

### Row 2

- [module `ikarita-reader-js::address`](ikarita-reader-js/address.md) · The addresses and the path calls of one file (22a, 22c): the walk of `parse` gives each node to `Collector::node`, which keeps the strings, the calls and the bindings of the file; `finish` finds the head of each argument of a request call (the request rule, D305) and gives the facts. · uses 4, used by 3
- [module `ikarita-reader-js::request`](ikarita-reader-js/request.md) · The path of a request in an App whose folders are its routes: the folder of the routes, the code that runs before it, the folder that asks the database, the folder of the pieces of the pages, and the tables. · uses 20, used by 1

### Row 3

- [module `ikarita-reader-js::env`](ikarita-reader-js/env.md) · The environment variables that a file reads with a fixed name (21a, "VariableFact"): the name, never its value. · uses 1, used by 3
- [module `ikarita-reader-js::packages`](ikarita-reader-js/packages.md) · The packages of the catalog that the Apps declare and the files import, and the environment variables that the files read (21a): the facts that the core joins with the catalog. · uses 12, used by 1
- [module `ikarita-reader-js::parse`](ikarita-reader-js/parse.md) · The parse of one code file with tree-sitter (19a, "The parser"; 19c, "The imports that count"): its imports with a fixed text, the first line of each kind of import that the reader cannot follow, and its file comment. · uses 13, used by 20
- [module `ikarita-reader-js::reaches`](ikarita-reader-js/reaches.md) · How many exported functions of a file reach another file: `lib/email.ts` has 19 functions, and each one calls the file that sends. · uses 6, used by 1

### Row 4

- [module `ikarita-reader-js::data_calls`](ikarita-reader-js/data_calls.md) · What a file says about the tables of a database and about the side that runs it: the tables of Drizzle, the queries of Prisma and Drizzle, and `"use client"` or `"use server"`. · uses 3, used by 2
- [module `ikarita-reader-js::relations`](ikarita-reader-js/relations.md) · The other tables that a query reads: `include: { team: true }` of Prisma and `with: { team: true }` of Drizzle, and the relations of a Drizzle schema that say which table such a name is (35c). · uses 2, used by 2
- [module `ikarita-reader-js::taken`](ikarita-reader-js/taken.md) · The names that a file takes from another one, and the names that it gives to an element of JSX: they say which code calls a server action. · uses 2, used by 2

### Row 5

- [module `ikarita-reader-js::blocks`](ikarita-reader-js/blocks.md) · The statements at the top of a file, each with the names that it gives and the names that it uses: one function of a file does not use what another one uses (33g, "The addresses to check"). · uses 5, used by 9
- [module `ikarita-reader-js::inner`](ikarita-reader-js/inner.md) · What is inside one statement at the top of a file: the functions that an object holds by name, and the calls that can start a sign-in. · uses 4, used by 2

### Row 6

- [module `ikarita-reader-js::calls`](ikarita-reader-js/calls.md) · The address facts and the path calls of the kept files (22a, 22c): one fact for each file, host and `request` (or variable), and one for each file and path, with the lowest line; the path calls only in an App with the output `website`. · uses 7, used by 1
- [module `ikarita-reader-js::clients`](ikarita-reader-js/clients.md) · The packages that the code gives a value of the environment, a key or an address: they are the client of something outside (35c). · uses 4, used by 2
- [module `ikarita-reader-js::loose`](ikarita-reader-js/loose.md) · The loose code files and the files of the Apps that no part owns (19a, 19b). · uses 7, used by 1
- [module `ikarita-reader-js::reads`](ikarita-reader-js/reads.md) · The paths that the kept files read, from the root of the repository (28a, "How a reader finds a content folder"): the core finds the folder of each one. · uses 10, used by 1
- [module `ikarita-reader-js::run`](ikarita-reader-js/run.md) · One run of the reader before its facts: the Apps, the parse of their code files, the imports between the files and the files that each App keeps. · uses 9, used by 9
- [module `ikarita-reader-js::sign_in`](ikarita-reader-js/sign_in.md) · The files that set up a sign-in library: they call its set-up function, or a function of a package of the repository that calls it. · uses 9, used by 4
- [module `ikarita-reader-js::stays_out`](ikarita-reader-js/stays_out.md) · What the map says about the parts of component files that the reader does not read (25b, "What stays out"; D385). · uses 7, used by 1

### Row 7

- [module `ikarita-reader-js::keep`](ikarita-reader-js/keep.md) · Which code files an App keeps (19b, "What is left out", "An import brings a file back", "One-time helpers"; D223): the reasons by the path and by the text, the files that an import of kept code brings back, and the one-time helpers that only a script reaches. · uses 6, used by 1
- [module `ikarita-reader-js::parts`](ikarita-reader-js/parts.md) · The parts of the reader (19a, "The Apps"; 19b, "Folders and files", "Descriptions"): one App, its folders between the App folder and a kept code file, and each kept code file. · uses 12, used by 3
- [module `ikarita-reader-js::scan`](ikarita-reader-js/scan.md) · What the reader takes from the list of files before a parse (19a): the files and folders of the tree, each `package.json`, the folders of a crate or a Go module, the Wrangler files and the scripts that each HTML file loads. · uses 8, used by 20
- [module `ikarita-reader-js::tsconfig`](ikarita-reader-js/tsconfig.md) · The configuration of TypeScript of a file (19c, "The paths of tsconfig"): its `tsconfig.json` or `jsconfig.json`, with the files that it extends or references, and `baseUrl`, `paths`, `outDir` and `rootDir`. · uses 5, used by 4

### Row 8

- [module `ikarita-reader-js::entries`](ikarita-reader-js/entries.md) · What the TypeScript and JavaScript reader did not look for (19a, "The entries of what the map did not look for"; D46): the texts, and the entries of the imports that give no relation. · uses 2, used by 9
- [module `ikarita-reader-js::entry`](ikarita-reader-js/entry.md) · The entry files of an App (19b, "An import brings a file back" and "Descriptions"): the files that run it, which are always kept, and the first of them that gives the description of the App. · uses 3, used by 1
- [module `ikarita-reader-js::framework`](ikarita-reader-js/framework.md) · The pages and the routes of frameworks (22c, "The pages and routes of frameworks"): Next.js (the app router and the pages router), Astro, SvelteKit and Nuxt (25b, D384) list their pages and route handlers by the names of their files, with the route path as label (D312, D313). · uses 5, used by 1
- [module `ikarita-reader-js::vercel`](ikarita-reader-js/vercel.md) · The crons of `vercel.json` (21c, "The crons of `vercel.json`"): one job for each distinct route of a file, with its schedules, and the relation `runs` from the job to the App of the folder of the file. · uses 8, used by 2

### Row 9

- [module `ikarita-reader-js::alias`](ikarita-reader-js/alias.md) · The fixed aliases of frameworks (25a, "The aliases of frameworks"; D381). · uses 5, used by 1
- [module `ikarita-reader-js::resolve`](ikarita-reader-js/resolve.md) · How a module name finds a file (19c, "How a module name finds a file"; D224): the first step that applies decides. · uses 6, used by 8

### Row 10

- [module `ikarita-reader-js::apps`](ikarita-reader-js/apps.md) · The Apps (19a, "The Apps"; D221): packages, Worker projects with no `package.json`, plain websites and programs with no `package.json`, in four steps. · uses 5, used by 17
- [module `ikarita-reader-js::word`](ikarita-reader-js/word.md) · The word, the outputs and the tags of an App (19a, "The word, the outputs and the tags"; D227): only from `package.json`, the Wrangler files and the names of files. · uses 6, used by 3

### Row 11

- [module `ikarita-reader-js::browser`](ikarita-reader-js/browser.md) · The browser code of an App of another reader (27a, "One box for a Rails app"; D423). · uses 5, used by 4
- [module `ikarita-reader-js::child`](ikarita-reader-js/child.md) · The parse of the reader in its parse child (19a, "The limits"; 03e; D163). · uses 4, used by 11
- [module `ikarita-reader-js::component`](ikarita-reader-js/component.md) · The block scanner of the component files (25a, "The blocks"; D376): the script blocks of a `.vue`, `.svelte` or `.astro` file, with the rules of their compilers. · uses 3, used by 2
- [module `ikarita-reader-js::host`](ikarita-reader-js/host.md) · Finds the Rails or PHP app whose box takes the JavaScript of its folder, and says which folders belong to that app. · uses 2, used by 2
- [module `ikarita-reader-js::importmap`](ikarita-reader-js/importmap.md) · `config/importmap.rb` of a Rails app, read as data (27e, "The import map"; D420, D474): `pin "name"`, `pin "name", to: "file.js"` and `pin_all_from "app/javascript/<folder>", under: "<prefix>"`, one call on a line. · uses 1, used by 2
- [module `ikarita-reader-js::leave`](ikarita-reader-js/leave.md) · What is left out of an App by the path of a file (19b, "What is left out", "By a name of a folder" and "By the name of a file"; D203, D223). · uses 2, used by 6
- [module `ikarita-reader-js::manifest`](ikarita-reader-js/manifest.md) · The configuration files that the reader reads as data (19a): the keys of a `package.json`, and the read of a JSON file with its limits. · uses 2, used by 6
- [module `ikarita-reader-js::nuxt`](ikarita-reader-js/nuxt.md) · The source folder of a Nuxt app (25b, "The source folder"; D384). · uses 2, used by 2
- [module `ikarita-reader-js::prisma`](ikarita-reader-js/prisma.md) · The provider of a Prisma schema (21a, "The Prisma provider"): the reader reads a schema as text and finds the line `provider = "<value>"` of each block `datasource <name> {`. · uses 1, used by 3
- [module `ikarita-reader-js::read_calls`](ikarita-reader-js/read_calls.md) · The calls of one file that read files (28a, "How a reader finds a content folder"; D505): the path of each call, as far as it is a fixed text. · uses 3, used by 2
- [module `ikarita-reader-js::workers`](ikarita-reader-js/workers.md) · The Wrangler files, as the TypeScript and JavaScript reader reads them (19a): by the rules of 06a for the files and their order of preference, and only the keys `main` and the served folder of each scope. · uses 3, used by 1

### Row 12

- [module `ikarita-reader-js::doc`](ikarita-reader-js/doc.md) · The file comment of a code file (19b, "Descriptions"; D226): the first comment that is not for a tool or a licence, when an empty line, an import or nothing comes after it, or when it has a tag of a file. · uses 1, used by 3
- [module `ikarita-reader-js::exports`](ikarita-reader-js/exports.md) · `exports` and `imports` of a `package.json`, and the patterns of the paths of `tsconfig.json` (19c, "Exports and imports", "The paths of tsconfig"): the keys with their targets, and the key that a module name matches. · uses 1, used by 2
- [module `ikarita-reader-js::handlers`](ikarita-reader-js/handlers.md) · The handlers of a JavaScript Worker (21c, "The handlers of a JavaScript Worker"; D282): each method or property `fetch`, `scheduled`, `queue` or `email` of the `export default` of a file, an object literal or a class. · uses 1, used by 1
- [module `ikarita-reader-js::html`](ikarita-reader-js/html.md) · What the reader takes from an HTML file (19a, "The configuration that the reader reads as data", "Step 3"): the `src` of each `<script>`, and whether the text is a page or the template of a server. · uses 0, used by 1
- [module `ikarita-reader-js::kinds`](ikarita-reader-js/kinds.md) · The kinds of the parts of the TypeScript and JavaScript reader (19a, 19b; D204, D220): an App, its folders and its code files, and the job of a route of `vercel.json` (21c). · uses 1, used by 7
- [module `ikarita-reader-js::listen`](ikarita-reader-js/listen.md) · The ports of the programs (27c, "Local addresses", D441): a start script of a `package.json` with `--port N`, `--port=N`, `-p N` or `PORT=N` listens on port N. · uses 0, used by 1
- [module `ikarita-reader-js::literal`](ikarita-reader-js/literal.md) · The value of an escape sequence of a string of JavaScript, for a module name with a fixed text (19c). · uses 0, used by 3
- [module `ikarita-reader-js::loads`](ikarita-reader-js/loads.md) · The modules that the code loads by a call, `await import("./x")`, and the names that it takes from them. · uses 2, used by 3
- [module `ikarita-reader-js::named`](ikarita-reader-js/named.md) · The names that a file exports at its top (22c, "The methods of a route"): `export function GET`, `export async function GET`, `export const GET = …`, `export const { GET, POST } = …`, `export { handler as GET }`, `export { GET } from "./x"`, and the line of `export default`. · uses 1, used by 3
- [module `ikarita-reader-js::paths`](ikarita-reader-js/paths.md) · The paths of the repository (19a, "Rules for the whole reader"): the folder and the name of a path, a path from a folder, and the kinds of files by their extension. · uses 0, used by 27
- [module `ikarita-reader-js::stack`](ikarita-reader-js/stack.md) · The size of the stack on which the reader parses (19a): tree-sitter parses with a stack of its own, and the reader walks a tree with a cursor, not by recursion; the large stack is a margin for the code of the libraries. · uses 0, used by 1
