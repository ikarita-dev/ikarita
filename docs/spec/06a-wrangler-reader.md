---
type: Spec
title: "ikarita v0 spec — the Wrangler reader: files, parse and fields"
description: "How the Wrangler reader of ikarita v0 finds the Wrangler files, parses TOML, JSON and JSONC with lines, which keys it reads for each kind of data store, its errors, what it does not read, and its example repositories."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-24T16:53:32+09:00" }
---

This file is the first of two files on the Wrangler reader. The Wrangler
reader is Rust code inside the tool (D74, D75). It reads the configuration
files of Cloudflare Workers and gives the data stores as parts (D33). This
file specifies how the reader finds its files, how it parses them, which
keys it reads, when it stops, what it does not read, and its example
repositories.

[The Wrangler reader: data stores](/spec/06b-wrangler-stores.md) specifies
which declarations are one data store, the stable names, the facts and the
shared names. The boundary of a reader is in
[The reader boundary](/spec/03a-reader-boundary.md). The model is in
[The parts](/spec/02a-parts.md), [The content of a part](/spec/02b-part-content.md)
and [The stable names](/spec/02d-stable-names.md).

# Rules for the whole reader

- The reader reads only the files of the tree that the core gives it
  (D59). It runs no command: it needs no `wrangler`, no `node` and no
  network (D59). It never uses the `CommandRunner`.
- It reads no environment variable, no `.env` file, no `.dev.vars` file and
  no file that Wrangler writes (`.wrangler/`).
- It gives no relation in v0, and one from `0.1.0-alpha.5` ("Relations"
  below).
- It needs no configuration and no setting (D18, D57).
- "Byte order" is the order of the UTF-8 bytes of two texts.
- A line number starts at 1. A line is counted by LF characters: the line
  of a byte is 1 plus the number of LF bytes before it. A CR before an LF
  changes nothing.

# How the reader finds its files

The reader finds the Wrangler files itself, with no configuration (D18).

1. A **candidate** is each file in the list whose name is exactly
   `wrangler.toml`, `wrangler.json` or `wrangler.jsonc`, in any folder.
2. Skip a candidate in a skipped folder (see "Skipped folders" in
   [The reader boundary](/spec/03a-reader-boundary.md)), and a candidate
   with a folder in its path named `tests`, `examples` or `benches`, which
   the Wrangler reader also skips. Reason: a Worker there is a test, an
   example, build output or a package of a different project, and these
   are not parts (D35). `recognises` uses the same rule.
3. Take the candidates of each folder. In each folder, the reader reads one
   file only, in this order of preference: `wrangler.json`, then
   `wrangler.jsonc`, then `wrangler.toml`. This is the order in which
   Wrangler itself looks for its file (D134).
4. For each other candidate of that folder, the reader does not open the
   file. It adds the entry `Wrangler files that a different Wrangler file
   in the same folder replaces`, with the place `{ path: <that file>,
   line: null }`.
5. The **Wrangler files** are the files that step 3 keeps. The reader
   reads them in byte order of path. So each folder has at most one
   Wrangler file, and the folder of a Wrangler file names it.

When there is no candidate, `recognises` is false and the core does not
call `read` (see [The reader boundary](/spec/03a-reader-boundary.md)).

# The parse

The reader parses each Wrangler file into a tree of values in which each
key and each value has a byte range. It changes the byte range of a key
into a line.

1. **Size and encoding.** A file of more than 10000000 bytes (10 MB)
   gives `BrokenManifest`; the reader never reads more of it. A real
   Wrangler file has a few KB. The file must be UTF-8. The reader removes
   one byte order mark (EF BB BF) at the start. A file that is not valid
   UTF-8 gives `BrokenManifest`. A file that the system cannot read gives
   the error `ReadFailed` (03a): the file is in the list of the tree.
2. **TOML** (`wrangler.toml`). The reader parses TOML 1.0 with the crate
   `toml_edit` (`MIT OR Apache-2.0`), in its form that keeps the span of
   each key and value. It is the same crate that the Rust reader uses for
   the line of a key in `Cargo.toml` (see the list of libraries in
   [The reader boundary](/spec/03a-reader-boundary.md)). The forms `[[d1_databases]]`,
   `d1_databases = [{ … }]` and `[env.staging]` are all the same data.
3. **JSON and JSONC** (`wrangler.json`, `wrangler.jsonc`). The reader
   parses both names with the same rules: JSON with `//` and `/* */`
   comments and with a trailing comma after the last item of a list or an
   object, and no other extension. ikarita uses a parser of its own (no
   library): it keeps the line of each key and value, it does not recurse
   (the open lists and objects are on a stack of its own), and it refuses
   a nesting deeper than 1 000 lists and objects. After a key and its `:`,
   a value is required. An escape `\u` of a lone surrogate (for example
   `"\ud800"`) gives the character U+FFFD (`JSON.parse` keeps it, but a
   Rust text cannot hold it).
   Reason: one rule for both names never refuses a file that Wrangler
   reads, and a hostile file gives an error, never a crash.
4. In an object with two equal keys, the last key wins, as in Wrangler.
   (TOML refuses two equal keys: that is a parse error.)
5. The top of the file must be a table (TOML) or an object (JSON).
6. A file that the parser refuses gives `BrokenManifest`. The tool stops
   and writes no map (D59; see "Errors" below).

The reader evaluates nothing. It does not replace `${…}` or any other
text in a value.

# The keys that the reader reads

The reader reads the same keys at the top level and inside each
environment. A **scope** is the top level of the file, or the table of one
environment. The key path of a scope is empty for the top level and
`env.<name>.` for an environment.

| Kind | TOML (top level) | JSON (top level) | Fields of each entry |
| --- | --- | --- | --- |
| `d1` | `[[d1_databases]]` | `"d1_databases": [ { … } ]` | `binding` (required), `database_name` |
| `r2` | `[[r2_buckets]]` | `"r2_buckets": [ { … } ]` | `binding` (required), `bucket_name` |
| `kv` | `[[kv_namespaces]]` | `"kv_namespaces": [ { … } ]` | `binding` (required), `id` |
| `queue`, producer | `[[queues.producers]]` | `"queues": { "producers": [ { … } ] }` | `binding` (required), `queue` |
| `queue`, consumer | `[[queues.consumers]]` | `"queues": { "consumers": [ { … } ] }` | `queue` (required); no binding |
| `durable-object` | `[[durable_objects.bindings]]` | `"durable_objects": { "bindings": [ { … } ] }` | `name` (required, the binding name), `class_name` (required), `script_name` |
| (the Worker) | `name = "…"` | `"name": "…"` | the name of the Worker |
| (the served website, from `0.1.0-alpha.5`) | `main`, `assets.directory`, `site.bucket`, `pages_build_output_dir` | the same | one fact `served-folder`: see [The website that a Worker serves](/spec/19d-served-website.md) |
| (the Worker of the file, from `0.1.0-alpha.11`) | `main` | the same | one `WorkerMainFact` for the top level and for each environment with its own `main`, from the root, with the line of the key; a `main` that leaves the repository gives none. The core joins the file to the App of its `main` ([The core: the join](/spec/07e-core-join.md), D361) |
| (environments) | `[env.<name>]` | `"env": { "<name>": { … } }` | each key of this table, in the scope `env.<name>.` |

In an environment, the TOML forms are `[[env.<name>.d1_databases]]` and so
on, and the JSON form is the same object inside `"env": { "<name>": … }`.

- Each **entry** is one item of one of these lists. The reader keeps, for
  each entry: the Wrangler file, the scope (null for the top level, else
  the name of the environment), the kind, the binding name (none for a
  consumer), the fields of the table, and the **line of the entry**: the
  line of its `binding` key (`name` for a Durable Object, `queue` for a
  consumer).
- A field that the table does not mark as required can be missing, for
  example in a template or with the automatic provisioning of Wrangler.
  [The data stores](/spec/06b-wrangler-stores.md) says what a missing
  field gives.
- The reader does not read `database_id`, `preview_database_id`,
  `preview_bucket_name`, `preview_id`, `migrations_dir`,
  `jurisdiction`, `environment` of a Durable Object binding, or any other
  field of an entry. A field that it does not read can have any type.
- An environment does not inherit the bindings of the top level in
  Wrangler. So the reader takes the entries of an environment only from the
  table of that environment. An environment that has no `d1_databases`
  has no D1 database. The reader never copies a top-level entry into an
  environment.
- A list can be empty. A missing list gives no entry.

The **Worker names** of a Wrangler file are used only to find the Worker
of a `script_name` (see [The data stores](/spec/06b-wrangler-stores.md)):
the top-level `name`, and for each environment `<n>`, the `name` of that
environment, or else `<top-level name>-<n>`, as Wrangler names the Worker
of an environment. A file with no top-level `name` has only the names that
its environments set.

# Errors

A Wrangler file that the reader cannot parse or use gives
`BrokenManifest`, and the tool stops with no map (D59; see
[The reader boundary](/spec/03a-reader-boundary.md)). The same is true for
a file that parses but has a key that the reader reads with a value of the
wrong type, or with a required field missing (D134).

Reason for the second rule: Wrangler itself refuses such a file, so it is
a mistake that the developer must correct. A map that skips the entry is a
partial map, and it would show a data store as removed in the change view.
The hook still lets the commit pass (D73), so the stop does not block
work.

`BrokenManifest { path, line, message }` has the path of the file, the line
of the key or value (null when no line applies), and one of these exact
messages. `<key>` is the key path with list indexes from 0, for example
`env.staging.d1_databases[1].binding`.

| When | `message` |
| --- | --- |
| The file is not UTF-8 | `it is not UTF-8 text` |
| The TOML parser refuses it | `it is not valid TOML` |
| The JSON parser refuses it | `it is not valid JSON` |
| The top is not a table or an object | `the top of the file is not a table` |
| A list key is not a list, or an item is not a table | `<key> must be a list of tables` |
| `queues`, `durable_objects`, `env` or `env.<name>` is not a table | `<key> must be a table` |
| A read field or a `name` is not a string | `<key> must be a string` |
| A required field is missing | `<key> is missing` |
| A read field or a `name` is an empty string | `<key> must not be empty` |
| A `script_name` has `/`, `:`, `@`, `~`, white space or a control character | `<key> is not a Worker name` |
| The file has more than 10000000 bytes | `it is larger than 10000000 bytes (10 MB)`; line null |
| Two entries of one kind in one scope have the same binding name | `the binding name <name> is two times in <list key>`, for example `env.staging.d1_databases`; the line of the second entry |

The line of a parse error is the line that the parser reports. For a
missing field, it is the line of the start of the entry. The tool prints
the line of
[The commands: output and messages](/spec/10d-commands-output.md) (code
`broken-manifest`), for example:

```text
ikarita: crates/shop-api/wrangler.toml:9: d1_databases[0].binding must be a string. Repair the file, then run the command again.
```

# What the reader does not read

The reader reads only the keys above. For each key of the next table that
is present in a scope of a Wrangler file, it adds one entry to
`notLookedFor` with the place `{ path: <the file>, line: <the line of the
key> }` (D46). The text is a noun phrase with no prefix.

| Key in a scope | `text` |
| --- | --- |
| `services` | `service bindings between Workers` |
| `triggers` | `cron triggers` |
| `routes`, `route` | `Worker routes and custom domains` |
| `hyperdrive` | `Hyperdrive configurations` |
| `vectorize` | `Vectorize indexes` |
| `ai` | `Workers AI bindings` |
| `analytics_engine_datasets` | `Analytics Engine datasets` |
| `browser` | `Browser Rendering bindings` |
| `vars`, `secrets`, `secrets_store_secrets` | `variables and secrets of a Worker` |
| `migrations` | `migrations of Durable Objects` |
| `workflows`, `dispatch_namespaces`, `mtls_certificates`, `send_email`, `pipelines`, `tail_consumers`, `containers`, `ratelimits`, `images`, `assets`, `version_metadata`, `ai_search`, `ai_search_namespaces`, `flagship`, `unsafe` | `other Wrangler bindings`; from `0.1.0-alpha.5`, `assets` gives this entry only when it has no `directory` |

And these entries:

| When | `text` | `place` |
| --- | --- | --- |
| A consumer entry has `dead_letter_queue` | `dead-letter queues` | the file, the line of that key |
| A consumer entry | `relations between a Worker and the queue that it consumes` | the file, the line of the entry |
| A folder has a second candidate (step 4 above) | `Wrangler files that a different Wrangler file in the same folder replaces` | the skipped file, line null |

From `0.1.0-alpha.8` the reader reads the hosts of `route` and `routes`
and the `vars` whose value is an address ([22a](/spec/22a-addresses.md),
D307, D309). The entry `Worker routes and custom domains` stays only for
a route with `*` in its host; the entry `variables and secrets of a
Worker` stays.

From `0.1.0-alpha.7` the reader reads `triggers.crons` and makes the
jobs of the consumers ([21c](/spec/21c-jobs.md), D281), so the entries
`cron triggers` and `relations between a Worker and the queue that it
consumes` go away.

The general entry `external services and databases outside Cloudflare`
of [The content of a part](/spec/02b-part-content.md) covers the databases
outside Cloudflare (D33). The reader does not repeat it. From
`0.1.0-alpha.7` the core joins the services and the databases of the
catalog, and two general entries replace this one
([21a](/spec/21a-services-databases.md)). A secret that is
set with a command, outside the file, is not in the tree, so the map never
sees it.

# Relations

From `0.1.0-alpha.5`, the reader gives one relation: a Worker serves a
website (D225, [19d](/spec/19d-served-website.md)). The core makes a static
folder from the served folder when it is in the tree and is no website
([28a](/spec/28a-content-and-static-folders.md), D715).

The Wrangler reader gives no `UsesFact` in v0. Its link to the code is the
shared name of each binding (see
[The data stores](/spec/06b-wrangler-stores.md)). A service binding (a
Worker that uses a Worker) and a queue consumer (a Worker that takes the
messages of a queue) are not relations in v0, and the entries above say
so.

# The files of each part

A data store owns no file and has no folder. The reader gives, for each
part, `ownFiles: []` and `folder: null`, and it gives `notOwned: []`. A
Wrangler file belongs to the part whose folder contains it, or to no part,
as [The content of a part](/spec/02b-part-content.md) says for the other
files of a folder.

# Sameness

The same tree gives the same facts, byte for byte (D69, D72).

- No fact holds an absolute path, a time, a value of the environment, or
  the version of a crate.
- The reader reads the Wrangler files in byte order of path, and the
  environments of a file in byte order of name, not in the order of the
  file.
- Each choice of the rules (the representative entry, the label of a KV
  namespace, the qualifier) uses byte order of names and paths, never the
  order of keys or lines in a file. Only `code` and the places use a line.
- The order of each list is in
  [The data stores](/spec/06b-wrangler-stores.md) ("Order"). The order of
  `notLookedFor` is the order of the model.

# The example repositories of this reader

Each is a small, made-up repository with its expected map data (D77).
[Example repositories](/spec/03b-example-repositories.md) specifies their
form, and it and [The smaller examples](/spec/03d-small-examples.md) hold
the complete list, with what each example proves. The Wrangler reader
needs these examples of that list:

- `example-shop` and `example-fleet`;
- `wrangler-all-kinds`, `wrangler-same-resource`,
  `wrangler-environments`, `wrangler-broken-file`,
  `wrangler-file-preference`, `wrangler-skipped-folders`,
  `wrangler-wrong-type`, `wrangler-duplicate-binding`,
  `wrangler-env-cross`, `wrangler-kv-identity`,
  `wrangler-durable-objects`, `wrangler-missing-names`,
  `wrangler-not-read`;
- `mixed-binding-join`, which tests the join by folder (see
  [The core](/spec/07a-core-map.md)).

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D18, D57 | How the reader finds its files; Rules for the whole reader |
| D33 | The keys that the reader reads; What the reader does not read |
| D35 | How the reader finds its files (skipped folders) |
| D46 | What the reader does not read |
| D59 | Rules for the whole reader; The parse; Errors |
| D69, D72 | Sameness |
| D73 | Errors |
| D74, D75 | The introduction |
| D77 | The example repositories of this reader |
| D134 | How the reader finds its files; Errors |
| D225 | The keys that the reader reads; Relations |

# Related

- [The Wrangler reader: data stores](/spec/06b-wrangler-stores.md)
- [The reader boundary](/spec/03a-reader-boundary.md)
- [Example repositories](/spec/03b-example-repositories.md)
- [The smaller examples](/spec/03d-small-examples.md)
- [The parts](/spec/02a-parts.md)
- [The content of a part](/spec/02b-part-content.md)
- [The stable names](/spec/02d-stable-names.md)
- [The core](/spec/07a-core-map.md)
- [The website that a Worker serves](/spec/19d-served-website.md)
- [The commands: output and messages](/spec/10d-commands-output.md)
