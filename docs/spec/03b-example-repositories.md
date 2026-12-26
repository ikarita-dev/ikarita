---
type: Spec
title: "ikarita v0 spec — adding a reader and the example repositories"
description: "Specifies how a contributor adds a reader after v0, and the example repositories that test each reader, each pattern and the core."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-26T14:05:58+09:00" }
---

This file specifies how a contributor adds a reader after v0, and the
example repositories: where they are, their form, how the tests compare
them, and the content of `example-fleet`. This file,
[The example repository example-shop](/spec/03f-example-shop.md) and
[The smaller examples](/spec/03d-small-examples.md) hold the complete list
of the example repositories of v0; a reader file names the examples that
it needs by the names of these files. The boundary of a reader is in
[The reader boundary](/spec/03a-reader-boundary.md), and the patterns are
in [The patterns](/spec/03c-patterns.md). The model is in
[The parts](/spec/02a-parts.md),
[The content of a part](/spec/02b-part-content.md) and
[The stable names](/spec/02d-stable-names.md).

# Adding a reader after v0

A contributor adds a reader in these steps:

1. Write the reader as Rust code inside the tool, with the boundary of
   [The reader boundary](/spec/03a-reader-boundary.md). Give it a new
   identifier.
2. Declare its kinds in the reader, each with its role and its word (02a).
   Their stable names are `<kind>:<path>` (02d). Nothing changes in the core or
   in the page, and `format` stays (D204). The test `tests/roles.rs` proves it with a throwaway reader, and fails
   when a kind of a reader is in the code of the core or of the view.
3. Add the reader to the fixed list of readers, after the readers of v0.
4. Add a reader file to the spec, with its patterns, its descriptions, its
   tags and its entries of `notLookedFor`.
5. Add example repositories for each part kind, each pattern and each
   error of the reader.
6. Run the tests. All examples, old and new, must pass.

What stays open after v0, with no design in v0:

- **A reader as an outside program.** The boundary is data: `Facts` has a
  JSON form with the field names of the reader boundary. A later tool can take the
  same facts from an outside program, through the same door as the costly
  extraction layer. It needs an answer for safety first, because the hook
  runs the tool at each commit (D75).
- **The costly extraction layer** (D25). rust-analyzer, rustdoc JSON or a
  call graph can later give more `UsesFact`s, with a new value of `fact`.
  A new value changes the map data, so `format` goes up by 1.
- **A pattern as data**, if patterns become many.

# The example repositories

Each reader comes with small example repositories and the expected map of
each. The tests compare them (D77). All examples are made up: no code, no
name and no text from a real project.

## The form of an example

Each example is a folder `testdata/examples/<name>/` at the root of the
repository of ikarita:

| Path | Content |
| --- | --- |
| `repo/` | The made-up repository, as plain files. |
| `expected/map.json` | The expected map data. |
| `expected/docs/ikarita/` | The expected committed map. |
| `expected/error.txt` | Only for an example that must stop: the exact lines that `map` writes on standard error, with no colour: the line with the prefix `ikarita: `, then the detail lines with two spaces at the start (at most 20, then `  … <n> more lines`), each line with LF at its end. Such an example has no `map.json`. |
| `expected/messages.txt` | Only for an example whose run prints a warning or a note: the exact lines of standard error, in order. |
| `expected/change.json` | Only for the `now` example of a pair: the expected change data of [The core: the change](/spec/07c-core-change.md), with `<name>-before` as the compared map. |
| `expected/places.json` | The expected places: `{ "now": [LevelPlaces…], "compared": [LevelPlaces…] \| null }`, each list in the order of the levels of [The core: levels](/spec/07b-core-levels.md). `now` has the `LevelPlaces` of each level with no compared map ([The places: boxes and rows](/spec/08a-places-rows.md)); `compared` has them with `<name>-before` as the compared map, only for the `now` example of a pair, else null. |
| `expected/impact.json` | The impact marks of the reference walk of [The core: the impact](/spec/07d-core-impact.md), for each level and each part that the page can select. |

Each JSON file has the form of [The map data](/spec/02c-map-data.md): the
indent, the escapes and the line ends.

An example has only the expected files of the subjects that it tests. An
expected file that does not exist is not compared. The build step of a
subject adds the expected files of that subject to the examples
([The build order](/spec/16c-build-order.md) says which step adds
which).

The root `Cargo.toml` of ikarita excludes `testdata` from its workspace, so
that `cargo` never sees an example as a member of this workspace.

## How the test compares

The folder `testdata/examples/` holds the examples. When it does not
exist, the test passes with a note (the build steps of the readers add
the first examples). When it exists and holds no example, the test fails.

For each example, the test does these steps:

1. Copy `repo/` to a new temporary folder outside any Cargo or Go
   project, so that an outer `Cargo.toml` never changes the result. Make
   the `Tree`: the root is that copy, and the files are all regular files
   in it. The test uses no git.
2. Run the readers and the core, as `ikarita map` does.
3. Compare the map data with `expected/map.json`, byte for byte. Compare
   the set of files and the bytes of each file with `expected/docs/ikarita/`.
   Compare each other expected file of the example that exists
   (`messages.txt`, `change.json`, `places.json`, `impact.json`) with the
   result, byte for byte. A missing expected file is not compared.
   For an error example, compare the message with `expected/error.txt`:
   the lines that ikarita writes (with no two spaces at the start) must be
   the same; the detail lines, the text of `cargo` or `go`, are not
   compared, but the result must have at least one when the expected file
   has one. So a new version of `cargo` or `go` does not break the test.
   Check that no map was made. A run that stops with an error fails
   when the example has no `expected/error.txt`, or has a `map.json`.
4. Run steps 2 and 3 a second time, and check the same bytes.
5. Check that no file in `repo/` changed.

When a comparison fails, the test names the example and the first file
that is different, and prints the different lines.

## How a contributor changes an expected map

A change of a reader or of the core can change an expected map on
purpose. Then the contributor:

1. Runs the tests with `IKARITA_UPDATE_EXAMPLES=1`. The tests write each
   result over its expected file that exists, and pass. When the result
   changes from a map to an error or back, they remove `map.json` or
   `error.txt` and write the other one.
2. Reads the change of each expected file with `git diff`, and checks that
   each change is intended.
3. Commits the expected files with the change of the code.

Only the tests read `IKARITA_UPDATE_EXAMPLES`. The tool never reads it.
With `IKARITA_UPDATE_EXAMPLES=new`, the tests do the same, and also write
each expected file that does not exist yet; a build step uses it for the
expected files that it adds.

## How the builder writes an example

The spec does not give each byte of each example. The builder writes the
files of `repo/` of each example at the build step that first needs it:

1. Write the files from the facts that
   [The example repository example-shop](/spec/03f-example-shop.md),
   [The smaller examples](/spec/03d-small-examples.md), this file and
   [The committed map: examples](/spec/09d-committed-map-examples.md)
   give. These facts are binding: each name, text, line number, relation,
   count and file that they give must be exactly so.
2. Each other content is free, but made up, and it must not add a fact
   that changes a binding fact (for example a doc comment where the spec
   says "no description", or one more relation).
3. Make the expected files one time with `IKARITA_UPDATE_EXAMPLES=new`.
4. Read each expected file, and check it against the facts of the spec
   (for example the counts, the stable names and the lines of `09d`).
5. Commit `repo/` and the expected files together. From then on they are
   fixed: a later change follows "How a contributor changes an expected
   map".

## example-shop

The small, complete example. Level 1 has 9 parts and 12 relations; the
repository has 32 parts, 30 of them code parts, and 5 code parts have no
description. A second example, `example-shop-before`, is the same
repository at an earlier time; the core and the change view use the pair.
[The example repository example-shop](/spec/03f-example-shop.md) gives
the content of both: the parts, the relations, the texts and the lines
that the other spec files show, and the Wrangler file.

## example-fleet

**Purpose.** The hard case: a level 1 with many parts and many relations,
to prove that the places and the views stay readable and that the tool
stays fast. Level 1 has 31 parts and 140 relations; the repository has 154
parts in all. A second example, `example-fleet-before`, is the same
repository at an earlier time (see "example-fleet-before" below), so that
the change view of the large case has each mark.

Level 1:

| Parts | Outputs |
| --- | --- |
| `fleet-api`, `fleet-dispatch`, `fleet-webhooks` | `worker` |
| `fleet-admin` | `desktop-app` |
| `fleet-cli`, `fleet-reports`, `fleet-simulator` | `binary` |
| `fleet-routing`, `fleet-tracking`, `fleet-billing`, `fleet-drivers`, `fleet-vehicles`, `fleet-orders`, `fleet-notifications`, `fleet-auth`, `fleet-domain`, `fleet-storage`, `fleet-events`, `fleet-geo`, `fleet-http-kit`, `fleet-telemetry`, `fleet-types`, `fleet-errors`, `fleet-config` | `library` |
| `go-module:tools/importer`, `go-module:tools/loadgen` | none |
| `d1:fleet-production` (`DB`), `d1:fleet-audit` (`AUDIT`), `r2:fleet-files` (`FILES`), `kv:CACHE`, `kv:SESSIONS` | none |

The 128 Cargo dependencies (each crate is written without `fleet-`):

| Crate | Uses |
| --- | --- |
| api | routing tracking billing drivers vehicles orders notifications auth http-kit telemetry config errors types |
| dispatch | routing tracking drivers vehicles orders events geo telemetry config errors types |
| webhooks | billing orders notifications auth http-kit events telemetry config errors |
| admin | drivers vehicles orders billing auth domain http-kit config types errors |
| cli | orders drivers vehicles storage config errors types telemetry |
| reports | billing orders tracking storage telemetry config types |
| simulator | routing tracking geo domain events config |
| routing | geo domain vehicles storage errors types |
| tracking | geo domain events storage telemetry errors types |
| billing | orders domain storage events errors types |
| drivers | domain storage auth errors types |
| vehicles | domain storage errors types |
| orders | domain storage events errors types |
| notifications | events domain http-kit config errors types |
| auth | domain storage config errors types |
| domain | types errors |
| storage | domain config errors types |
| events | domain types errors telemetry |
| geo | types errors |
| http-kit | errors telemetry config |
| telemetry | config types |
| errors | types |
| config | errors types |

The 12 bindings: api → `SESSIONS`, `FILES`; dispatch → `CACHE`; webhooks →
`CACHE`; reports → `FILES`; tracking → `CACHE`; auth → `SESSIONS`; billing
→ `AUDIT`; storage → `DB`, `AUDIT`, `FILES`; events → `AUDIT`.

The parts inside (a `*` marks a part with no description):

| Crate | Modules |
| --- | --- |
| api | routes handlers state auth |
| dispatch | routes handlers state auth* error jobs |
| webhooks | routes handlers state auth* error |
| admin | routes* handlers* state auth |
| cli | routes handlers state auth* error |
| reports | routes handlers state auth error |
| simulator* | routes handlers state auth |
| routing | model service rules store |
| tracking | model service rules store error* convert |
| billing | model service rules store error convert |
| drivers | model service rules store* error convert |
| vehicles | model service rules store error* |
| orders | model service rules store* |
| notifications | model* service rules store error |
| auth | model service* rules* store error* convert |
| domain | model* service rules store |
| storage | model* service* rules* store |
| events | model service rules store error |
| geo | model* service* rules store error convert* |
| http-kit | model service rules store error |
| telemetry* | model service rules store |
| types | model service* rules store error* |
| errors | model service rules store* error convert* |
| config | model service* rules* store* |

`tools/importer`* has the Go packages `cmd/importer` (binary),
`internal/parse`* and `internal/send`. `tools/loadgen`* has `cmd/loadgen`
(binary) and `internal/plan`*. Neither has a root package. So 33 of 149
code parts have no description.

It must cover these cases:

- three Wrangler files (in `fleet-api`, `fleet-dispatch` and
  `fleet-webhooks`), each of which binds the same five resources: `DB`
  (`fleet-production`), `AUDIT` (`fleet-audit`), `FILES` (`fleet-files`),
  and the KV namespaces `CACHE` and `SESSIONS`, with the same `id` in each
  file: each resource is one part;
- two KV namespaces, whose stable name is the binding name (D116);
- crates that write binding names (`reports` and the libraries
  `tracking`, `billing`, `auth`, `storage` and `events`); each has a
  normal dependency on `worker`, because the Rust reader reads binding
  names only in such a crate;
- each `use` line from a module to a different crate goes to a crate that
  is a Cargo dependency, so level 1 has exactly 140 relations;
- Go modules with no root package, so with no description (D112).

Its entry points are these, and no other: `Worker fetch` of `fleet-api`,
`fleet-dispatch` and `fleet-webhooks` (in each root file); `Desktop
command list_trips` and `Desktop command move_trip` (module
`fleet-admin::handlers`); `CLI fleet assign` and `CLI fleet status` (module
`fleet-cli::routes`, with the clap root `#[command(name = "fleet")]`).

## example-fleet-before

`example-fleet-before` differs from `example-fleet` in these ways, and in
no other (D153):

1. **A new crate.** It has no `fleet-simulator` (the crate and its four
   modules). So in the pair, `crate:fleet-simulator` and its modules are
   new, and the lines from `fleet-simulator` on level 1 are new.
2. **A removed crate.** It has the crate `fleet-legacy-import` in
   `crates/fleet-legacy-import` (output `binary`; Cargo dependencies on
   `fleet-orders` and `fleet-storage`; no modules; a doc comment). So in
   the pair, `crate:fleet-legacy-import` is removed, and its two lines on
   level 1 are removed.
3. **Three changed crates.**
   - `fleet-billing`: the root doc comment of `src/lib.rs` is different.
   - `fleet-routing`: its `Cargo.toml` has no dependency on `fleet-geo`,
     and no module of it names `fleet_geo`: in `example-fleet`, the line
     `use fleet_geo::Unit as GeoUnit;` comes after the last `use` line of
     `src/service.rs`, and each other line of the crate is the same. So the line `fleet-routing` →
     `fleet-geo` is new in the pair.
   - `fleet-api`: one line of the body of its root file `src/lib.rs` is
     different; its doc comment is the same.
4. **A changed data store.** `crates/fleet-api/wrangler.toml` has no
   environment `staging` for `SESSIONS`: in `example-fleet` that file has
   `[[env.staging.kv_namespaces]]` with the binding `SESSIONS` and a
   different `id`. So `kv:SESSIONS` has the new fact `environment` in the
   pair.

The other parts of level 1 that use a changed part get the mark "may be
affected". The test writes `expected/change.json` and `compared` of
`expected/places.json` of `example-fleet` from this pair.

## Smaller examples

Each other case has its own small example: one for each case of a reader,
one for each pattern (D79) and one for each case of the places.
[The smaller examples](/spec/03d-small-examples.md) lists them, each with
what it proves.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D25, D75 | Adding a reader after v0 |
| D77 | The example repositories |
| D79 | Smaller examples (one for each pattern) |
| D107 | example-shop (the content is in the example-shop file) |
| D112 | example-fleet |
| D116 | example-fleet (KV names) |
| D153 | example-fleet-before |

# Related

- [The reader boundary](/spec/03a-reader-boundary.md)
- [The smaller examples](/spec/03d-small-examples.md)
- [The patterns](/spec/03c-patterns.md)
- [The parts](/spec/02a-parts.md)
- [The stable names](/spec/02d-stable-names.md)
- [The Rust reader: files, manifests, crates and tags](/spec/04a-rust-reader.md)
- [The example repository example-shop](/spec/03f-example-shop.md)
- [The core: the change](/spec/07c-core-change.md)
- [The places: boxes and rows](/spec/08a-places-rows.md)
- [The repository of ikarita](/spec/16a-repository.md)
