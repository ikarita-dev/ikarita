---
type: Spec
title: "ikarita v0 spec — adding a reader and the example repositories"
description: "Specifies how a contributor adds a reader after v0, and the example repositories that test each reader, each pattern and the core."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T08:28:54+09:00" }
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
2. Add its kinds and the grammar of their stable names to the model. A new
   kind changes the map data, so `format` goes up by 1.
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
| `expected/error.txt` | Only for an example that must stop: the exact message, and no `map.json`. |
| `expected/messages.txt` | Only for an example whose run prints a warning or a note: the exact lines of standard error, in order. |
| `expected/change.json` | Only for the `now` example of a pair: the expected change data of [The core: the change](/spec/07c-core-change.md), with `<name>-before` as the compared map. |
| `expected/places.json` | The expected `LevelPlaces` of each level ([The places: boxes and rows](/spec/08a-places-rows.md)), with no compared map, and, for the `now` example of a pair, with the compared map. |

The root `Cargo.toml` of ikarita excludes `testdata` from its workspace, so
that `cargo metadata` reads an example as a repository of its own.

## How the test compares

For each example, the test does these steps:

1. Make the `Tree`: the root is `repo/`, and the files are all regular
   files in it. The test uses no git.
2. Run the readers and the core, as `ikarita map` does.
3. Compare the map data with `expected/map.json`, byte for byte. Compare
   the set of files and the bytes of each file with `expected/docs/ikarita/`.
   Compare each other expected file of the example (`messages.txt`,
   `change.json`, `places.json`) with the result, byte for byte.
   For an error example, compare the message with `expected/error.txt`,
   and check that no map was made.
4. Run steps 2 and 3 a second time, and check the same bytes.
5. Check that no file in `repo/` changed.

When a comparison fails, the test names the example and the first file
that is different, and prints the different lines.

## How a contributor changes an expected map

A change of a reader or of the core can change an expected map on
purpose. Then the contributor:

1. Runs the tests with `IKARITA_UPDATE_EXAMPLES=1`. The tests write each
   result over its expected file, and pass.
2. Reads the change of each expected file with `git diff`, and checks that
   each change is intended.
3. Commits the expected files with the change of the code.

Only the tests read `IKARITA_UPDATE_EXAMPLES`. The tool never reads it.

## example-shop

The small, complete example. Level 1 has 9 parts and 12 relations; the
repository has 31 parts, 29 of them code parts, and 5 code parts have no
description. A second example, `example-shop-before`, is the same
repository at an earlier time; the core and the change view use the pair.
[The example repository example-shop](/spec/03f-example-shop.md) gives
the content of both: the parts, the relations, the texts and the lines
that the other spec files show, and the Wrangler file.

## example-fleet

**Purpose.** The hard case: a level 1 with many parts and many relations,
to prove that the places and the views stay readable and that the tool
stays fast. Level 1 has 31 parts and 140 relations; the repository has 154
parts in all.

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

# Related

- [The reader boundary](/spec/03a-reader-boundary.md)
- [The smaller examples](/spec/03d-small-examples.md)
- [The patterns](/spec/03c-patterns.md)
- [The parts](/spec/02a-parts.md)
- [The stable names](/spec/02d-stable-names.md)
- [The Rust reader: files, cargo, crates and tags](/spec/04a-rust-reader.md)
- [The example repository example-shop](/spec/03f-example-shop.md)
- [The core: the change](/spec/07c-core-change.md)
- [The places: boxes and rows](/spec/08a-places-rows.md)
- [The repository of ikarita](/spec/16a-repository.md)
