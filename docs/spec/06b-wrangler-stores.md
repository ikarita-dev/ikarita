---
type: Spec
title: "ikarita v0 spec — the Wrangler reader: data stores"
description: "How the Wrangler reader of ikarita v0 decides which entries are one data store, gives each data store its stable name, label, code, facts and shared names, and one complete example."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-18T01:54:44+09:00" }
---

This file is the second of two files on the Wrangler reader. It specifies
how the entries of
[the first file](/spec/06a-wrangler-reader.md) become data stores: which
entries are one data store, the stable name, the label, `code`, the facts
and the shared names, and the order of each list. It ends with one
complete example.

The grammar of a stable name is in
[The stable names](/spec/02d-stable-names.md). The join of a shared name
with a binding name in the code is in [The core](/spec/07a-core-map.md); this
file says only what the reader gives for it.

# Words of this file

- **Entry**, **scope**, **line of the entry**, **Worker names**: see
  [the first file](/spec/06a-wrangler-reader.md).
- The **resource name** of an entry: `database_name` (D1), `bucket_name`
  (R2), `queue` (queue), `class_name` (Durable Object). A KV entry has no
  resource name in Wrangler (D116). An entry is **named** when it has a
  resource name.
- A **binding set** is the set of entries of one Wrangler file with the same
  kind and the same binding name, in all scopes. A consumer is in no
  binding set.
- The **representative** of a binding set is its top-level entry. When the
  binding set has no top-level entry, it is the entry of the environment
  whose name is first in byte order (D35). A scope has at most one entry
  of a binding set, because a second one is an error.

# The identity of an entry

The identity says which resource of Cloudflare an entry names. Two
entries with the same identity are the same resource.

| Kind | Identity |
| --- | --- |
| `d1`, `r2` | named: the kind and the resource name; not named: the binding set of the entry |
| `queue` | the queue name (`queue` is required for a consumer; a producer with no `queue` has the binding set as identity) |
| `kv` | with `id`: the `id`; with no `id`: the binding set of the entry |
| `durable-object` | the **home** of the class and the `class_name` (see below) |

**The home of a Durable Object class.** A class is code of one Worker. So
the same `class_name` in two Workers is two classes.

1. A binding with no `script_name` names a class of its own Worker. The
   home is the Wrangler file of the entry.
2. A binding with `script_name` S names a class of the Worker S. When
   exactly one Wrangler file of the tree has S in its Worker names, the
   home is that file. So a binding in Worker B with `script_name` `shop-api`
   and a binding in `shop-api` with no `script_name` are one class.
3. When no Wrangler file, or more than one, has S in its Worker names, the
   home is "the Worker S outside the repository".

# Which entries are one data store

The reader makes the data stores in these steps. Each entry ends in
exactly one data store.

1. Take the representative of each binding set. These are the **primary**
   entries.
2. Each distinct identity of a primary entry is one data store. All
   primary entries with that identity belong to it, also in different
   Wrangler files (D116).
3. Each other entry of a binding set (an entry of an environment that is not the
   representative) belongs:
   1. to the data store whose identity is the identity of the entry, when
      there is one (the resource wins);
   2. else to the data store of the representative of its binding set. The entry
      is then a variant of that data store in its environment (D35).
4. Each consumer belongs:
   1. to the data store whose identity is its queue name, when there is
      one;
   2. else, when step 3.2 put producer entries with that queue name into
      data stores, to that data store; when there are several, to the one
      whose label is first in byte order, then the one whose first
      Wrangler file is first in byte order;
   3. else to a new data store with the queue name as identity. Several
      consumers with that name are one data store.

These cases follow:

| Case | Result |
| --- | --- |
| Two Workers bind the D1 database `shop-production`, as `DB` and as `SHOP_DB` | One data store with both bindings and both files (D116). |
| Top level `DB` = `shop-production`; `env.staging` `DB` = `shop-staging`; no other declaration of `shop-staging` | One data store `d1:shop-production`; the fact `environment: staging: shop-staging` (step 3.2). |
| As above, and the top level of Worker B declares `shop-staging` | Two data stores. The entry of `env.staging` of the first Worker belongs to `d1:shop-staging` (step 3.1). `d1:shop-production` has no staging fact. |
| A Worker declares `DB` only in `env.production` (`shop-prod`) and `env.staging` (`shop-staging`) | One data store `d1:shop-prod`; the fact `environment: staging: shop-staging`, and `environment: production`. |
| A top-level declaration of the last case is added later, with the name `shop-main` | The representative changes: `d1:shop-prod` is removed and `d1:shop-main` is added. A part with a new stable name is one part removed and one part added (D34). |
| A producer of `orders` and a consumer of `orders`, in two Workers | One data store; the facts say which Worker produces and which consumes. |
| The same KV `id` with the bindings `CACHE` and `PAGES` | One data store; its label is `CACHE`. |
| Two KV `id`s with the binding `CACHE` in two Workers | Two data stores: `kv:CACHE@workers/a` and `kv:CACHE@workers/b`. |
| The class `Cart` with no `script_name` in two Workers | Two data stores: `durable-object:Cart@<folder>` each. |

Reason for step 3.1: a resource that a Worker declares at its top level is
a data store of its own. When an environment of a different Worker uses
it, that environment uses that data store, not a variant of a different
one. The rule also never joins two top-level resources into one part (D133).

# Stable names and labels

The **label** of a data store is its resource name:

| Data store | Label |
| --- | --- |
| named (`d1`, `r2`, `queue`) | the resource name |
| `durable-object` | the `class_name` |
| `kv` with `id`, and each data store whose identity is a binding set | the binding name. For a KV `id` with several binding names: the binding name of its primary entries that is first in byte order (D116). |

The stable name is `<kind>:<label>`, for example `d1:shop-production`
(D34, D116). When two or more data stores of one kind have the same label,
each of them except a named D1 database, R2 bucket or queue takes a
**qualifier**: `<kind>:<label>@<qualifier>` (D133). (Two named data stores of
one of these kinds never have the same label.)

| Data store | Qualifier |
| --- | --- |
| identity is a binding set | the folder of its Wrangler file |
| `kv` with `id` | the folder of the first Wrangler file in byte order among its primary entries whose binding name is the label |
| `durable-object` with a home in the tree | the folder of the home |
| `durable-object` with a home outside the repository | the `script_name` |

The folder has the form of [The stable names](/spec/02d-stable-names.md)
(`.` for the root folder). A folder has at most one Wrangler file, and a
file has at most one primary entry for each kind and binding name, so the
qualifiers of one label are different. When two data stores still get the
same stable name (only with an odd folder name equal to a `script_name`),
the reader stops with `SameStableName` and the places of their `code`.

Examples: a D1 entry with no `database_name` and the binding `DB` in
`workers/jobs`, and a named database `DB` elsewhere, give `d1:DB@workers/jobs`
and `d1:DB`. A data store that gets a qualifier because a second one
appears gets a new stable name: one part removed, one part added (D34).

# The part of each data store

| Field | Value |
| --- | --- |
| `name` | the stable name above |
| `kind` | `d1`, `r2`, `kv`, `queue` or `durable-object` |
| `label` | the label above |
| `parent` | null: a data store is on level 1 (D31) |
| `outputs`, `tags`, `entryPoints`, `pages` | empty |
| `docComment`, `manifestDescription` | null: the facts describe a data store (D52) |
| `code` | the first Wrangler file in byte order that has an entry of the data store, and in it the lowest line of an entry of the data store (D28) |
| `span`, `ownFiles`, `folder` | null, `[]`, null |
| `facts` | the next section |
| `sharedNames` | the section after it |

# Facts

The facts of a data store, in this order of names. Each value is a
string. Two equal facts are one fact.

| `name` | Value | When |
| --- | --- | --- |
| `binding` | a binding name of an entry | each entry with a binding |
| `database-name`, `bucket-name`, `queue-name`, `class-name` | the resource name of the data store | a named data store (D1, R2, queue) and each Durable Object; none for a KV namespace |
| `defined-in` | the path of the home of the class | a Durable Object with a home in the tree |
| `script-name` | the `script_name` | a Durable Object with a home outside the repository |
| `environment` | `<environment>`, or `<environment>: <resource name>` when the resource name of the entry is not the label | each entry of an environment |
| `producer` | the Worker of the entry | each queue producer entry |
| `consumer` | the Worker of the entry | each queue consumer entry |
| `worker` | the top-level `name` of the file | each Wrangler file with an entry of the data store and a top-level `name` |
| `wrangler-file` | the path of the file | each Wrangler file with an entry of the data store |

- "The Worker of the entry" is the top-level `name` of its file, or the
  path of the file when it has no `name`.
- An entry with no resource name (each KV entry) gives the name of the
  environment only. An unnamed data store (a binding set) with a named
  variant gives `<environment>: <name>`: the name is not the label.
- The reader does not give `database_id` or the KV `id`. They are not
  secret, but they are long numbers that tell a reader nothing; the
  stable name, the binding and the Wrangler file already tell two data
  stores apart (D133).

Order: by name in the order of the table, then by value in byte order.

# Shared names

The core joins a binding name in the code with a data store by a shared
name (D78). For each entry with a binding (each entry except a consumer),
the reader puts one shared name on the data store of that entry, with the
shape `PartSharedName` of
[The reader boundary](/spec/03a-reader-boundary.md):

```text
PartSharedName { type: "binding", kind, name, place }
```

- `kind` is the kind of the data store; `name` is the binding name of the
  entry; `place` is `{ path: <the Wrangler file>, line: <the line of the
  entry> }`.
- An entry of each scope gives its own shared name. So a binding that the
  top level and `env.staging` both declare gives two shared names, with
  two lines.
- The core uses the folder of `place.path` as the scope of the join with
  the binding names that the Rust reader finds in the code (see
  [The core](/spec/07a-core-map.md)). Two data stores can carry the same
  binding name in the same folder: the top level and an environment that
  uses a resource of a different Worker (step 3.1).
- A consumer has no binding and gives no shared name.

Order: by `kind` (byte order), then `name`, then `place.path`, then `place.line`. The
parts are in byte order of stable name; `notLookedFor` has the order of
the model.

# Example

Two Wrangler files of a repository like `example-shop`. The numbers at
the left are line numbers; they are not in the files.

`crates/shop-api/wrangler.toml`:

```text
 1 name = "shop-api"
 2 main = "build/worker/shim.mjs"
 3 compatibility_date = "2026-11-01"
 4
 5 [build]
 6 command = "worker-build --release"
 7
 8 [[d1_databases]]
 9 binding = "DB"
10 database_name = "shop-production"
11 database_id = "00000000-0000-0000-0000-000000000001"
12
13 [[r2_buckets]]
14 binding = "FILES"
15 bucket_name = "shop-files"
16
17 [[queues.producers]]
18 binding = "ORDERS"
19 queue = "shop-orders"
20
21 [[durable_objects.bindings]]
22 name = "CARTS"
23 class_name = "Cart"
24
25 [[migrations]]
26 tag = "v1"
27 new_sqlite_classes = ["Cart"]
28
29 [[env.staging.d1_databases]]
30 binding = "DB"
31 database_name = "shop-staging"
32
33 [[env.staging.r2_buckets]]
34 binding = "FILES"
35 bucket_name = "shop-files"
```

`workers/shop-jobs/wrangler.jsonc`:

```text
 1 // The Worker that runs the jobs of the shop.
 2 {
 3   "name": "shop-jobs",
 4   "main": "build/worker/shim.mjs",
 5   "compatibility_date": "2026-11-01",
 6   "d1_databases": [
 7     {
 8       "binding": "SHOP_DB",
 9       "database_name": "shop-production",
10     },
11   ],
12   "kv_namespaces": [{ "binding": "CACHE", "id": "0f2c9a" }],
13   "queues": { "consumers": [{ "queue": "shop-orders" }] },
14   "durable_objects": {
15     "bindings": [
16       { "name": "CARTS", "class_name": "Cart", "script_name": "shop-api" },
17     ],
18   },
19   "triggers": { "crons": ["0 3 * * *"] },
20 }
```

In the TOML file, `A` is `crates/shop-api/wrangler.toml`; in the JSONC
file, `J` is `workers/shop-jobs/wrangler.jsonc`. The reader gives five
parts (all with `parent: null`, no outputs, no description, no own files):

| Part (label) | `code` | Facts | Shared names |
| --- | --- | --- | --- |
| `d1:shop-production` (`shop-production`) | A, 9 | `binding: DB`, `binding: SHOP_DB`, `database-name: shop-production`, `environment: staging: shop-staging`, `worker: shop-api`, `worker: shop-jobs`, `wrangler-file: A`, `wrangler-file: J` | `d1 DB` A 9, `d1 DB` A 30, `d1 SHOP_DB` J 8 |
| `durable-object:Cart` (`Cart`) | A, 22 | `binding: CARTS`, `class-name: Cart`, `defined-in: A`, `worker: shop-api`, `worker: shop-jobs`, `wrangler-file: A`, `wrangler-file: J` | `durable-object CARTS` A 22, `durable-object CARTS` J 16 |
| `kv:CACHE` (`CACHE`) | J, 12 | `binding: CACHE`, `worker: shop-jobs`, `wrangler-file: J` | `kv CACHE` J 12 |
| `queue:shop-orders` (`shop-orders`) | A, 18 | `binding: ORDERS`, `queue-name: shop-orders`, `producer: shop-api`, `consumer: shop-jobs`, `worker: shop-api`, `worker: shop-jobs`, `wrangler-file: A`, `wrangler-file: J` | `queue ORDERS` A 18 |
| `r2:shop-files` (`shop-files`) | A, 14 | `binding: FILES`, `bucket-name: shop-files`, `environment: staging`, `worker: shop-api`, `wrangler-file: A` | `r2 FILES` A 14, `r2 FILES` A 34 |

In the facts, A and J stand for the full paths. The first part as a
`PartFact` (other fields as in the table above):

```json
{
  "name": "d1:shop-production", "kind": "d1", "label": "shop-production",
  "code": { "path": "crates/shop-api/wrangler.toml", "line": 9 },
  "facts": [
    { "name": "binding", "value": "DB" },
    { "name": "binding", "value": "SHOP_DB" },
    { "name": "database-name", "value": "shop-production" },
    { "name": "environment", "value": "staging: shop-staging" },
    { "name": "worker", "value": "shop-api" },
    { "name": "worker", "value": "shop-jobs" },
    { "name": "wrangler-file", "value": "crates/shop-api/wrangler.toml" },
    { "name": "wrangler-file", "value": "workers/shop-jobs/wrangler.jsonc" }
  ],
  "sharedNames": [
    { "type": "binding", "kind": "d1", "name": "DB", "place": { "path": "crates/shop-api/wrangler.toml", "line": 9 } },
    { "type": "binding", "kind": "d1", "name": "DB", "place": { "path": "crates/shop-api/wrangler.toml", "line": 30 } },
    { "type": "binding", "kind": "d1", "name": "SHOP_DB", "place": { "path": "workers/shop-jobs/wrangler.jsonc", "line": 8 } }
  ]
}
```

Why: the staging entry of `DB` names `shop-staging`, which no top level
declares, so it is a variant (step 3.2). The binding `CARTS` of
`shop-jobs` has `script_name: shop-api`, the Worker name of A, so it is
the class of A (home rule 2). The consumer of `shop-orders` joins the
producer's data store (step 4.1). The staging environment declares no
queue and no Durable Object, so it has none (no inheritance).

`notLookedFor` from this reader, in the order of the model:
`cron triggers` (J, 19), `migrations of Durable Objects` (A, 25),
`relations between a Worker and the queue that it consumes` (J, 13).
From `0.1.0-alpha.7` only `migrations of Durable Objects` (A, 25) stays:
the reader gives the jobs `cron-trigger:shop-jobs` (J, 19) and
`queue-consumer:shop-jobs` (J, 13) in place of the two other entries
([21c](/spec/21c-jobs.md)).

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D28, D31 | The part of each data store (`code`, `parent`) |
| D34 | Stable names and labels; the cases of a new stable name |
| D35 | Words (representative); Which entries are one data store |
| D52 | The part of each data store; Facts |
| D78 | Shared names |
| D116, D133 | The identity of an entry; Which entries are one data store; Stable names and labels; Facts (D133: no identifiers) |

# Related

- [The Wrangler reader: files, parse and fields](/spec/06a-wrangler-reader.md)
- [The stable names](/spec/02d-stable-names.md)
- [The parts](/spec/02a-parts.md)
- [The reader boundary](/spec/03a-reader-boundary.md)
- [The core](/spec/07a-core-map.md)
