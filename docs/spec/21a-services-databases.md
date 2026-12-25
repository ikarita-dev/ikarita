---
type: Spec
title: "ikarita spec — outside services and databases from known packages"
description: "How 0.1.0-alpha.7 finds the outside services and the databases outside Cloudflare of a repository: the facts that each reader gives (the packages that a manifest declares and the code uses, the names of the environment variables that the code reads), the catalog join of the core, the parts, the relations, the facts, the entries of what the map did not look for, and the tests. The first of four files on 0.1.0-alpha.7."
tags: [ikarita, spec, alpha-7]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-25T20:14:42+09:00" }
---

This file is the first of four files on `0.1.0-alpha.7` (D213): the roles
Data (a database outside Cloudflare), Outside service and Job of D204.

| File | What it specifies |
| --- | --- |
| `21a` (this file) | The facts of the readers, the catalog join, the service and database parts, their relations and facts |
| [21b](/spec/21b-catalog.md) | The catalog of known packages: the file, its format, its rules, its tests, how a contributor adds a row, and the first rows |
| [21c](/spec/21c-jobs.md) | The jobs: Wrangler cron triggers, Wrangler queue consumers, `vercel.json` crons, and the part that runs a job |
| [21d](/spec/21d-services-view.md) | The card, the pictures, the committed pages, the data versions, the size of the script, the speed, and what `0.1.0-alpha.7` does not give |

Each rule of these four files that the lead took from the night plan is
"decided by the lead while the owner slept"; each other rule is "proposed
by the lead while the owner slept". The owner has confirmed none of them
(D272 to D289).

# The rules that hold for each fact

- **Code facts only** (D272). A fact comes from a manifest, an import, a
  configuration file or a literal text in the code. The tool uses no
  network, installs nothing and runs no code of the repository (D59).
- **The name of a variable, never its value** (D272). A reader gives the
  name of an environment variable that the code reads. It never reads a
  `.env` file, a `.dev.vars` file, a secret store or the environment of the
  tool.
- **No guess** (D273). A package that is not in the catalog of `21b` is
  not a service and not a database. The tool never decides from the name
  of a package, of a folder or of a variable that a service is there.
- The rules of sameness of 02a hold: the same code gives the same map data,
  byte for byte.

# The facts of the readers

Each language reader gives two new lists in its `Facts` (03a). The
Wrangler reader gives neither.

```text
Facts          { …, packages: [PackageFact], variables: [VariableFact] }
PackageFact    { from: StableName, ecosystem: Ecosystem, name: string,
                 package: string, variants: [string],
                 version: string | null, manifest: Path,
                 schema: Path | null, declared: bool, place: Place }
VariableFact   { from: StableName, name: string, place: Place }
Ecosystem      = "npm" | "crates" | "go"
```

## PackageFact

A `PackageFact` says that a code part declares or uses a third-party
package. The reader gives it only for a package that the catalog names
(`21b`, "The match"): the reader asks the catalog of `ikarita-model`, so
it never keeps facts for `serde` or `react`.

| Field | Meaning |
| --- | --- |
| `from` | the part: the App for a declared package; the deepest code part that holds the import for a used package |
| `ecosystem` | `npm` for the JavaScript reader, `crates` for the Rust reader, `go` for the Go reader |
| `name` | npm: the module name of the import as the code writes it, up to the first `?` (`stripe`, `@sentry/node`, `drizzle-orm/pg-core`), or the package name of the manifest key; crates: the package name of the dependency (`sqlx`, also when the manifest renames it); go: the import path (`github.com/stripe/stripe-go/v82/customer`) |
| `package` | the package as its manifest names it (D290): npm, the package of the module name (`drizzle-orm` for `drizzle-orm/pg-core`, `@sentry/node` for `@sentry/node/x`); crates, the package name; go, the module path of the `require` line of `go.mod` that holds the import path, or the import path when no line holds it |
| `variants` | crates: the features of the dependency that the manifest writes, in byte order; npm: for `@prisma/client`, the provider of the Prisma schema of the App (below); else empty |
| `version` | the version as the manifest writes it: `^14.2.0` (npm), the `req` of `cargo metadata` (`^0.8`), the version of the `require` line of `go.mod` (`v82.1.0`); null when the manifest gives none |
| `manifest` | the path of the manifest that declares the package: the nearest `package.json` that names it, the `Cargo.toml` of the crate, the `go.mod` of the Go module |
| `schema` | npm: for `@prisma/client`, the path of the first Prisma schema that gives the provider of `variants` (D290); a configuration file has its line when one line names the engine (D896); else null |
| `declared` | true: the fact comes from the manifest, and `place` is the line of its key; false: the fact comes from the code, and `place` is the line of the import or the path |
| `place` | see `declared` |

For one `from`, `ecosystem`, `name`, `declared` and file, the reader gives
one fact: the one with the lowest line. The order of the list: by `from`,
then `ecosystem`, `name`, `declared` (false first), path, line.

## What each reader gives

| Reader | Declared (`declared: true`) | Used (`declared: false`) |
| --- | --- | --- |
| JavaScript (`js`) | each key of `dependencies` and `optionalDependencies` of the `package.json` of an App (19a) | each import of a kept file (19c) whose module name is not a path of the repository, whose package the nearest `package.json` above declares in one of its four lists (19c, the rule of `declared`), and that the catalog names |
| Rust (`rust`) | each normal dependency of a crate (`kind` null in `cargo metadata`, also an optional one and one of a `target` table), with the line of its key in `Cargo.toml` (the line of `name.workspace = true` for an inherited one) | each module and crate root whose code has a `use` line or a path (04c) whose first segment is the **extern name** of such a dependency |
| Go (`go`) | none: a `go.mod` lists the modules of the tests and the indirect modules too | each import of a built file of a Go package (05a), with the version and `go.mod` of its Go module |

- **The extern name** of a Rust dependency is its `rename` when the
  manifest renames it; else the `lib` of its row in the catalog when the
  row has one (`async-stripe` has `stripe`); else the package name with
  each `-` changed to `_`. `cargo metadata --no-deps` (04a) does not give
  the name of the library of a dependency, so the catalog holds it.
- **Development lists do not count** for a declared fact: `devDependencies`
  and `peerDependencies` of npm, the `dev` and `build` dependencies of
  Cargo (D35). A package in `devDependencies` that a kept file imports
  still gives a used fact, because the code uses it (a website bundles it).
- **A test, a script or a configuration file** gives no used fact: the
  reader reads only the files that the map keeps (D203, D223, D35).
- **The Prisma provider.** For an import of `@prisma/client`, the
  JavaScript reader reads the Prisma schema of the App: the files
  `prisma/schema.prisma`, `schema.prisma` and `prisma/schema/*.prisma`
  under the folder of the App, as text. In each, it finds the block
  `datasource <name> {` and its line `provider = "<value>"`. When all
  these files give exactly one provider, `variants` is `[<value>]`;
  else it is empty, and the reader adds the entry
  `Prisma schemas with no single provider`, with the place of the first
  schema (or the import when there is no schema). A schema file is a
  file of the App; no reader parses it in any other way.
- **A dependency that names no engine** (for example `sqlx` with no
  database feature, `@prisma/client` with no provider) gives its facts, and
  the catalog finds no row for it: no part. The reader adds the entry
  `database packages that do not name their engine`, with the place of the
  declared fact. The catalog marks such packages with the target `-`
  (`21b`), so the reader knows them.

## VariableFact

A `VariableFact` says that a code part reads an environment variable with
a fixed name. The reader gives one fact for each part, name and file,
with the lowest line. The name is the text as the code writes it.

| Reader | Forms that count (the name is a string literal or an identifier in the code) |
| --- | --- |
| JavaScript | `process.env.NAME`, `process.env["NAME"]`, `import.meta.env.NAME`, `Bun.env.NAME`, `Deno.env.get("NAME")`; a member `NAME` of an identifier `env` or of a member that ends in `.env` (`env.NAME`, `c.env.NAME`, `this.env.NAME`), when NAME has only capitals, digits and `_` and starts with a capital; the same names in a destructuring of these objects (`const { NAME } = process.env`) |
| Rust | a call of a path that ends with `env::var`, `env::var_os` or `dotenvy::var` with a string literal; the macros `env!` and `option_env!` with a string literal; the methods `secret` and `var` with a string literal (the `Env` of the `worker` crate) |
| Go | `os.Getenv`, `os.LookupEnv` with a string literal, through the name of the import of `"os"` |

- A name that is not a fixed text (`std::env::var(TOKEN_ENV)`,
  `process.env[key]`) gives no fact. The reader adds the entry
  `environment variables with a name that is not a fixed text`, with the
  place of the first such read of each file.
- **The form `env.NAME` is a convention, not a proof** (D279): in a Worker,
  the object `env` holds the variables, the secrets and the bindings. A
  binding is a data store, not a variable, so the core drops each name that
  is a binding name of the map (a shared name of type `binding`, 03a).
- The variables are not in the map data in `0.1.0-alpha.7`. The core uses
  them only for the facts of a service and a database (below). Reason: a
  new field on each code part would change each committed page that reads
  a variable, for a fact that the owner asked for on services.

# The catalog join

The core makes the services and the databases from the `PackageFact`s
of all readers, after the join of the bindings (07e) and before the
levels. It is the **catalog join** (D278). It has no rule for one reader:
it knows only the ecosystems and the rows of the catalog.

1. **The row.** For each `PackageFact`, find its row with the match of
   `21b`. A fact with no row, or with the target `-`, gives nothing more.
   The reader already left out the others; the core checks again.
2. **The part.** Each target of a row that a fact reaches is one part,
   once for the repository (D276, D277): `service:<id>` or
   `database:<id>`. Two packages of one service (`stripe` and
   `@stripe/stripe-js`), or of two languages (`stripe` on npm and
   `stripe-go`), give one part.
3. **The relation.** Each fact gives a `UsesFact` from `from` to the part,
   with the fact `package` (new in 02b), exact, and `found.name` = the
   `name` of the fact. The core merges these facts as each other fact
   (02b): one relation for each pair, `found` sorted.
4. **The facts of the part** (below).
5. **The check.** A `PackageFact` whose `from` is not a code part, or a
   `VariableFact` whose `from` is not a code part, is a defect of the
   reader (03a, "The core checks the facts").

The relation from an App that declares a package and from a file that
imports it are two relations. On the first picture they give one line,
App → service (07b). On the picture of the App, only the file gives a
line, because no line goes from the open part (08a). So a service that
the code reaches only through a configuration file (a wrapper of
`next.config.js`) still has its line from the App.

## The parts

| Field | Service | Database |
| --- | --- | --- |
| `name` | `service:<id>` | `database:<id>` |
| `kind` | `service` | `database` |
| `role` | `outside` | `data` |
| `form` | `plain` | `plain` |
| `word` | the kind word of the row (`payment service`) | the kind word of the row (`PostgreSQL database`) |
| `label` | the name of the row (`Stripe`) | the name of the row (`PostgreSQL`) |
| `parent` | null: level 1 | null: level 1 |
| `code` | the place of the first declared fact in the order of the facts; with no declared fact, the place of the first used fact | the same |
| `outputs`, `tags`, `entryPoints`, `pages`, `files` | empty | empty |
| `description`, `span` | null | null |

- `<id>` is the id of the target in the catalog: lowercase letters,
  digits and `-` (`stripe`, `aws-s3`, `postgresql`).
- The kinds `service` and `database` belong to the catalog join. The
  core declares them with the kinds of the readers, so the check of D217
  holds, and no reader may declare them (as `dir`, 02d).
- A database is one box for each engine and repository (D276). Two Apps
  that both use PostgreSQL give one box, also when they use two servers.
  The code does not say which server each one uses, so the card says it
  openly (`21d`). This is a real doubt of D276: the owner may prefer one
  box for each App and engine.

## The facts of a service and a database

In this order, each value a string (02a, "Facts"; the words are in
`21d`):

| `name` | Value | From |
| --- | --- | --- |
| `package` | `<name> <version> in <manifest>`; with no version, `<name> in <manifest>`; for a Rust dependency matched by a feature, `<name> <version> (feature <feature>) in <manifest>` | each distinct (name, version, manifest, feature) of a fact; the name is the field `package` of the fact (`drizzle-orm`, not `drizzle-orm/pg-core`; for Go the module path of the `require` line) |
| `schema` | the path of the file that sets the engine: a Prisma schema, or a configuration file (27c, 31c), with the line when one line names the engine: `config/database.yml:3` (D896) | the field `schema` of each fact matched by a variant |
| `default-of` | the same for a file that holds only a default (31c, D573) | the fields `schema` and `byDefault` |
| `variable` | a name | each `VariableFact` whose place is in a file of a used fact of this part; from `0.1.0-alpha.8` only when its name also starts with a prefix of the target, by the longest prefix (D323) |
| `variable-by-name` | a name | each other `VariableFact` of the repository whose name starts with a prefix of the target (`STRIPE_`), not already a `variable` |

- The binding names of the map are dropped (above).
- `variable` is exact: the file reads the variable and uses the package.
  It does not prove that the variable is the key of the service: the card
  says "variables that these files read", not "the key".
- `variable-by-name` is found by the name only. The card says so.
- Two equal facts are one fact; the order is by name in the order of the
  table, then by value in byte order.

# What the map did not look for

The general entry `external services and databases outside Cloudflare`
(02b, D33) is replaced by two entries:

| Text | Reason |
| --- | --- |
| `outside services and databases that no package of the catalog names` | D273 |
| `services that the code reaches by an address` | D288; from `0.1.0-alpha.8` `services that the code reaches by an address from configuration or a variable` ([22a](/spec/22a-addresses.md)) |

The readers add, with a place:

| Text | Reader | Place |
| --- | --- | --- |
| `database packages that do not name their engine` | Rust, JavaScript | the declared fact |
| `Prisma schemas with no single provider` | JavaScript | the first schema, or the import |
| `environment variables with a name that is not a fixed text` | each language reader | the first such read of each file |

# The tests

- **The catalog join, in the core** (unit tests on small facts): two
  packages of one service give one part; two ecosystems give one part; a
  fact with no row gives nothing; the target `-` gives nothing; the code
  place is the first declared fact; the facts of a part and their order;
  a binding name is never a variable; `variable-by-name` and `variable`
  never repeat a name.
- **Each reader** (unit tests and the examples of the ticket): each
  declared and used form of the table "What each reader gives"; the
  extern name of a Rust dependency (rename, `lib`, `-` to `_`); a
  development list gives no declared fact; a left-out file gives no used
  fact; each form of a variable, and each form that does not count
  (`env.lower`, `process.env[key]`); the Prisma provider with one, two and
  no schema.
- **The examples** of ticket 25: each service, database, relation, fact
  and entry in `expected/map.json`.
- **The sameness** of 02a: the map data of each example is the same
  after a second run and on a copy of the example in another folder.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D33, D46 | What the map did not look for |
| D35, D203, D223 | What each reader gives |
| D204, D207 | The parts |
| D272, D273 | The rules that hold for each fact |
| D276, D277 | The catalog join; The parts |
| D278 | The catalog join |
| D279 | VariableFact; The facts of a service and a database |
| D288 | What the map did not look for |

# Related

- [The catalog of known packages](/spec/21b-catalog.md)
- [The jobs](/spec/21c-jobs.md)
- [The card, the pictures and the pages of services, databases and jobs](/spec/21d-services-view.md)
- [The reader boundary](/spec/03a-reader-boundary.md)
- [The content of a part](/spec/02b-part-content.md)
- [The core: the join](/spec/07e-core-join.md)
- [Services and jobs (build ticket)](/build/tickets/25-services-and-jobs.md)
