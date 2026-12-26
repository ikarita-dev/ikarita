---
type: Spec
title: "ikarita spec — the jobs"
description: "The jobs of 0.1.0-alpha.7, only from declared schedules: the cron triggers and the queue consumers of a Wrangler file, and the crons of vercel.json; their parts, names, labels and facts; how a job connects to the part that runs it and to the queue that it takes messages from; the handlers of a JavaScript Worker; what is not a job; and the tests. The third of four files on 0.1.0-alpha.7."
tags: [ikarita, spec, alpha-7]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-26T14:31:46+09:00" }
---

This file is the third of four files on `0.1.0-alpha.7`. A job is code
that runs on a time or on a message, which the configuration declares
(02a, D206).

# What is a job

Only a declared schedule or consumer is a job (D206, D280):

| Source | Reader | One job for each |
| --- | --- | --- |
| `triggers.crons` of a Wrangler file (06a) | Wrangler | Wrangler file with at least one cron, in any scope |
| `queues.consumers` of a Wrangler file (06a) | Wrangler | Wrangler file with at least one consumer, in any scope |
| `crons` of a `vercel.json` | JavaScript | route `path` of each `vercel.json` |

These are **not** jobs:

- A schedule of GitHub Actions (`on.schedule` of a workflow): it runs the
  CI of the repository, not the app.
- A scheduler package with no literal schedule in a configuration file
  (`node-cron`, `tokio-cron-scheduler`, `robfig/cron`): the time is in
  code. A timer in the code is on the card of its part (D206), in a later
  release.
- A handler with no declaration: a Worker with a `scheduled` handler and
  no `triggers.crons` has no job (the entry point stays on its part).
- A job of a job service (Inngest, Trigger.dev): the package gives an
  outside service (21b), not a job.
- The `email` handler of a Worker: it runs on an e-mail, which Email
  Routing of the account declares, not the Wrangler file.

Reason for one job for each Worker, not for each cron: a Worker has one
`scheduled` handler and one `queue` handler. All its crons call the same
handler, and all its queues the same consumer. One box for each
expression would draw several boxes for one piece of code.

# The Wrangler reader

The reader reads two more keys in each scope (06a, "The keys that the
reader reads"):

| Key | TOML | JSON | Fields |
| --- | --- | --- | --- |
| `triggers.crons` | `[triggers]` `crons = ["…"]` | `"triggers": { "crons": ["…"] }` | a list of strings; each is one cron expression, as written |
| `queues.consumers` | as today (06a) | as today | `queue` (required) |

- `triggers` is a key that an environment inherits in Wrangler, unlike a
  binding: an environment with no `triggers` has the crons of the top
  level. An environment with `triggers.crons = []` has none.
- A value of the wrong type makes the file broken (06a, "Errors"), as each key that the
  reader reads (D134): `triggers must be a table`,
  `triggers.crons must be a list of strings`.
- The entries `cron triggers` and `relations between a Worker and the
  queue that it consumes` of 06a go away: the reader now reads both.

## The parts

| Field | Cron trigger | Queue consumer |
| --- | --- | --- |
| `kind` | `cron-trigger` | `queue-consumer` |
| `role`, `form` | `job`, `plain` | `job`, `plain` |
| `word` | `cron trigger` | `queue consumer` |
| `label` | the Worker of the file: its top-level `name`, else the folder of the file (`.` for the root) | the same |
| `name` | `cron-trigger:<label>`, with `@<folder>` when two jobs of one kind have the same label | `queue-consumer:<label>`, the same rule |
| `code` | the file, the line of the first `crons` key in byte order of scope (the top level first) | the file, the line of the first consumer entry |
| `parent`, `outputs`, `tags`, `entryPoints`, `pages`, `files`, `description`, `span` | as a data store (06b) | as a data store |

The grammar of 02d gets the job kinds of a Wrangler file in
`store-kind`: `"cron-trigger" / "queue-consumer"` (D281). The stable name
of a job of a Wrangler file has a name in place of a path, as a data store
(D218 named only data stores).

## The facts

| `name` | Cron trigger | Queue consumer |
| --- | --- | --- |
| `schedule` | each cron of the top level, as written | none |
| `queue` | none | each queue name of a consumer entry of the top level |
| `environment` | `<env>` for an environment that inherits the crons; `<env>: <cron>` for each cron of an environment with its own list; `<env>: none` for an empty list | `<env>: <queue>` for each consumer of an environment |
| `worker` | the top-level `name`, when there is one | the same |
| `wrangler-file` | the path of the file | the same |

Order: by name in the order of the table, then by value in byte order.
The words are in 21d. Cloudflare runs a cron trigger in UTC, so the word
of `schedule` says `UTC` (21d).

## The relations of a job

1. **A consumer takes the messages of its queue.** For each queue name of
   a consumer, the reader gives a `UsesFact` from the job to the queue data
   store of that name (06b, step 4), with the fact `consumes` (new in 02b,
   exact), `found.name` = the queue name, and the place of the consumer
   entry. The data store of the queue keeps its fact `consumer`.
2. **A job runs the code of its Worker.** The reader does not know the
   parts of the other readers, so it gives a `RunsFact` (a new list in
   `Facts`, like `served`, D234):

```text
RunsFact { job: StableName, main: Path, handler: string, place: Place }
```

`main` is the path of the `main` of the scope of the first cron (or
consumer), from the root, as 19d reads it; `handler` is `scheduled` or
`queue`; `place` is the place of `code` of the job. A file with no `main`
gives no `RunsFact`.

**The join of the core** (D281) finds the part that runs the job:

1. Take the part of "From" of 19d, "The join": the part that owns the
   file `main` when it is in the tree, else the App with the deepest
   folder at or above `main`. `build/worker/shim.mjs` of a Rust Worker
   gives the crate.
2. Let A be the App of that part (the part itself, or its part of level
   1). When exactly one part at or inside A owns an entry point of the
   interface `worker` with the label `handler`, take that part: the root
   module of the crate (the crate itself) for `#[event(scheduled)]` in
   `src/lib.rs`, the file `js-file:src/index.ts` for a JavaScript
   Worker. Else keep the part of step 1.
3. The relation goes from the job to that part, with the fact `runs`
   (exact), `found.name` = the handler, and `place` of the `RunsFact`.
4. When step 1 finds no part, there is no relation, and the core adds the
   entry `jobs whose code is not on the map`, with the place of the job.

The direction is "the job uses the code": when the code of the handler
changes, the job may break (D14). So a job is above the code that it runs
in each picture (D92, 21d).

# The crons of `vercel.json`

The JavaScript reader reads each `vercel.json` of the tree as data (as a
`package.json`, 19a; the rules of skipped folders of 03a), and also
recognises a tree with a `vercel.json` (03a, "Recognising files").

```json
{ "crons": [ { "path": "/api/cron/daily", "schedule": "0 5 * * *" } ] }
```

- Each item of `crons` with a string `path` and a string `schedule` gives
  one job for each distinct `path` of the file.
- A file that cannot be read, or a `crons` of another type, gives no job
  and the entry `vercel.json files that cannot be read`, with the place of
  the file (as D228: the file does not stop the tool).

| Field | Value |
| --- | --- |
| `kind`, `role`, `form`, `word` | `vercel-cron`, `job`, `plain`, `Vercel cron job` |
| `label` | the `path` of the item, `/api/cron/daily` |
| `name` | `vercel-cron:<path>`, with `@<folder of vercel.json>` when two files have the same path |
| `code` | the file, the line of the first item with that path |
| facts | `schedule`: each schedule of the path; `route`: the path; `vercel-file`: the path of the file |

**The relation.** The App of the folder of `vercel.json` (the App with the
deepest folder at or above it, from the reader's own Apps) runs the route.
The reader gives a `UsesFact` from the job to that App with the fact
`runs`, `found.name` = the path. The page or the route file that answers
the path is a page of a framework: from `0.1.0-alpha.8` the line goes to
that file when the routes of the App match the path with one owner
([22c](/spec/22c-website-api-pages.md), D315). A `vercel.json` with no App above it gives no relation and
the entry `jobs whose code is not on the map`.

# The handlers of a JavaScript Worker

The Rust reader finds `fetch`, `scheduled` and `queue` of a Rust Worker
(04d). The JavaScript reader gets the same entry points (D282), so the
join above finds the handler of a JavaScript Worker too:

- In a file that is the `main` of a Wrangler file (19d), an `export
  default` of an object literal or of a class gives one entry point of the
  interface `worker` for each method or property named `fetch`,
  `scheduled`, `queue` or `email`, with its line. The label is the name.
- `export default { fetch: app.fetch }` counts (a property named
  `fetch`). `export default app` (a Hono app) gives `fetch` only when the
  reader sees the property; else nothing.
- The pattern has the identifier `js-worker-handler` (03c).

This adds `fetch` to the committed page of each JavaScript Worker: a
small change of the committed map of such a user, on purpose.

# Paper test

| Repository | Jobs | Lines |
| --- | --- | --- |
| ikarita | `cron-trigger:ikarita-share` (`share-service/wrangler.toml`, `17 3 * * *`, `environment: test`) | → `crate ikarita-share-service`, `runs scheduled` (`#[event(scheduled)]` at `share-service/src/lib.rs:41`) |
| `rust-pattern-worker-event` | `queue-consumer:stock-worker` (`stock-updates`); its `scheduled` handler has no cron, so no cron job | → the crate (`queue` at `src/lib.rs:34`); → `queue:stock-updates` |
| `wrangler-all-kinds` | `queue-consumer:all-kinds` (`kinds-jobs`) | → `queue:kinds-jobs`; no code part: the entry `jobs whose code is not on the map` |
| `wrangler-env-cross` | `queue-consumer:b` (`events-staging`) | → `queue:events`, the data store of the queue `events-staging` (06b, step 4); no code part (the example has only Wrangler files): the entry `jobs whose code is not on the map` |
| `example-shop`, `example-fleet` | none | — |
| The other examples | none | — |

# The tests

- The Wrangler reader: crons at the top level, in an environment, inherited,
  and `[]`; two crons give one job; a consumer of two queues gives one job
  and two `consumes`; the label and the qualifier; each broken file
  message; the two removed entries.
- The join: `main` in the tree (a JavaScript file), `main` as build output
  (a Rust crate), one and two owners of a `scheduled` entry point, no part.
- `vercel.json`: one path with two schedules; two files with one path;
  a file that cannot be read; the App above it; no App.
- The JavaScript Worker handlers: an object, a class, a property `fetch:
  app.fetch`, a file that is not a `main`.
- The examples of ticket 25, and the changed expected files of the
  examples above.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D14, D92 | The relations of a job |
| D134, D228 | The Wrangler reader; The crons of `vercel.json` |
| D206, D280 | What is a job |
| D218, D281 | The parts; The relations of a job |
| D282 | The handlers of a JavaScript Worker |
| D288 | The crons of `vercel.json` (the route file waits) |

# Related

- [The declared schedules of Ruby](/spec/27e-ruby-rails-later.md):
  Solid Queue, sidekiq-cron and whenever (D418)
- [The declared schedules of Python](/spec/32g-python-jobs-addresses.md):
  Celery beat, APScheduler and Airflow (D635)

- [Outside services and databases from known packages](/spec/21a-services-databases.md)
- [The card, the pictures and the pages](/spec/21d-services-view.md)
- [The Wrangler reader](/spec/06a-wrangler-reader.md)
- [The Wrangler reader: data stores](/spec/06b-wrangler-stores.md)
- [The website that a Worker serves](/spec/19d-served-website.md)
- [Services and jobs (build ticket)](/build/tickets/25-services-and-jobs.md)
