---
type: Spec
title: "ikarita v0 spec — after v0, and the doors that stay open"
description: "Names each thing that comes after v0, so that a builder does not build it, and the door that the design of v0 keeps open for each; lists what is out of scope of ikarita and the rules that protect the doors."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-29T18:51:00+09:00" }
---

This file names each thing that is after v0. A builder of v0 must not
build it, and must not close its door. For each thing it gives the
decision that names it as later, or "named as later during the design"
when no decision says it, and the door: what the design of v0 does so that
the thing can come later with no break.

Nothing in this file is designed for after v0. The file gives no order
and no date. It also lists the things that are out of scope of ikarita,
and the rules of v0 that protect the doors.

# The goal after v0

- After v0 the goal has two parts. The depth for the developer stays.
  People who work in software and know it well, but do not write code
  every day (for example product managers), are also served (D21). The
  regular vibe coder comes later still (D21).
- The description of a part in v0 is its doc comment, and doc comments
  are written for developers (D52). Simpler text needs a second source of
  the description, from a language model (D21, D10). In v0 no text from a
  language model goes directly into the map (D54).
- **The door for a second source.** `Description` holds each source in its
  own field (`docComment`, `manifestDescription`), and `summary` is derived
  from them ([The content of a part](/spec/02b-part-content.md)). A new
  source is a new field, with a new value of `format`
  ([The map data](/spec/02c-map-data.md)). The committed map depends only
  on the code (D69), so a text from a model reaches the committed map
  only through the code, as in v0 (D54), or is shown outside it.
- **The door for other words.** "Part" and "kind" are neutral words of the
  model (D32). The word of a part is in the map data since format 2,
  because its reader gives it (D214); the other values are machine values,
  and their words are in the views ([The parts](/spec/02a-parts.md)).

# What is after v0

In the tables, "format + 1" means: the thing changes the map data, so
`format` of the map data goes up by 1 ([The map data](/spec/02c-map-data.md)).

## Views

| Thing | What it is | Named by | The door that v0 keeps open |
| --- | --- | --- | --- |
| The flow view | One request drawn as numbered steps through the parts | D29, D39 | The places of a level are the same in each view (D38), so a new view adds marks, not places. The position ignores an unknown key, and a value of `view` that a page does not know shows the structure view with a notice ([The position](/spec/12f-page-position-keys.md)). The steps need call facts, from the costly layer (below). |
| The data view | The tables of a data store and the parts that use them | D39 | It needs tables as parts (below). A data store is a part of the tree, and a part can contain parts (D31). |
| The deployment view | Environments, servers, scheduled jobs | D39 | The environments are already facts of each data store (D35), in the map data. |
| Groups | A set of parts with a name that is not in the code, chosen by a person or a language model | D37 | A group is not the tree: `parent` is only the containment of the code, and a part that contains parts is not a group (D37). A group must never change a stable name. Who chooses the names, and where the names live (v0 has no configuration file, D57), is not decided. |

## Parts

A new kind does not change the format (D214), and is added by a reader
([Adding a reader](/spec/03b-example-repositories.md)).

| Thing | What it is | Named by | The door that v0 keeps open |
| --- | --- | --- | --- |
| Interfaces as boxes | One box for each interface type of a part ("REST API", "MCP server", "CLI") | named as later during the design | v0 lists each entry point with its interface type (D33, D111). The boxes can be made from these lists with no new reader. |
| Actors | A box in front of an interface ("Browser", "Agent", "Terminal") | named as later during the design | A fixed rule from the interface type, which v0 already has. |
| Tables | The tables inside a data store, from `CREATE TABLE` in the migration files | D39, D45 | A data store can later contain parts. In v0 the migration files are only files of the part whose folder holds them. |
| External services (from known packages: built in `0.1.0-alpha.7`, [21a](/spec/21a-services-databases.md); by an address: specified for `0.1.0-alpha.8`, [22a](/spec/22a-addresses.md)) | A payment service, an email service | D33 | The map says `external services and databases outside Cloudflare` in "What the map did not look for" (D46). Such a part would come from a pattern, with a mark that it is not exact. |
| Pages as parts | Templates, grouped | named as later during the design | v0 lists each page on the part that owns it, with its place (D33, D106). `0.1.0-alpha.8` lists the pages of Next.js, Astro and SvelteKit the same way ([22c](/spec/22c-website-api-pages.md), D312). |
| Databases outside Cloudflare (from database libraries: built in `0.1.0-alpha.7`, [21a](/spec/21a-services-databases.md)) | From database libraries, a migration folder, a Compose file | named as later during the design | The same entry of "What the map did not look for". The data stores of v0 come only from the Wrangler reader; a new reader can give more. |
| Deployment units | A Compose service, an environment, a cron trigger | D39 | The facts of a data store keep its environments (D35). |
| Go packages as a tree | The Go packages of a Go module in a tree by their folders | named as later during the design | The stable name `go-package:<package folder>` holds the whole folder ([The stable names](/spec/02d-stable-names.md)). A tree changes `parent` and the files of the pages, never a stable name, so the change view still compares. |
| The function level | Functions inside a module | D9 | Each kind has its own prefix in the grammar of stable names. A function can get a new kind below `module`, with a name after the module path. |

## Relations

| Thing | What it is | Named by | The door that v0 keeps open |
| --- | --- | --- | --- |
| Calls over the network | For example a command-line tool that calls a server | D45 | The general entry `calls over the network` (D46). A relation holds a list of facts (`found`); a new fact is a new value of `fact`, format + 1. |
| SQL tables | The tables that a part reads or writes | D45 | From `0.1.0-alpha.56` the entries of [39b](/spec/39b-your-stack.md). A relation needs tables as parts. |
| A read and a write | Which parts read and which write a data store | D45 | From `0.1.0-alpha.56` the entries of [39b](/spec/39b-your-stack.md). |
| Calls through a trait | The targets of a call through a trait | D45 | The entry `calls through a trait` of the Rust reader. It needs the costly layer. |
| A data store through an internal module | The path from a module to a data store through an internal module | D45 | The relation of v0 starts at the code that names the binding (D45, [The core: the join](/spec/07e-core-join.md)). A later fact adds relations; it never changes the stable names. |
| A second type of relation | A relation that is not "uses" | D45 | In v0 each relation is "uses", so `Relation` has no type field. A new type is a new field, format + 1. Each relation still says exact or approximate, and how it was found (D48). |
| A renamed part as one part | A rename shown as one part that moved | D34 | In v0 a renamed part is one part removed and one part added (D34). The change data compares by stable name, so a later rule can join a removed and a new part in the change data only. |

## Sources and readers

| Thing | What it is | Named by | The door that v0 keeps open |
| --- | --- | --- | --- |
| The costly extraction layer | rust-analyzer, rustdoc JSON, call graphs | D25 | They can give more `UsesFact`s, with a new value of `fact` (format + 1) ([Adding a reader](/spec/03b-example-repositories.md)). No relation comes from a language model (D48). |
| A reader as an outside program | A reader that is not inside the binary | D75 | The boundary is data: `Facts` has a JSON form with the field names of the boundary ([The reader boundary](/spec/03a-reader-boundary.md)). It needs an answer for safety first, because the hook runs the tool at each commit (D75). |
| Other languages | Readers for other languages, also the HTML, JavaScript and CSS pages of the brief, and Rails, Next.js and Python | D17, D74–D79 | A reader is the boundary. A contributor adds a reader with the steps of [Adding a reader](/spec/03b-example-repositories.md): it goes after the readers of v0 in the fixed list, and all old examples must still pass. |
| Patterns for other frameworks | The entry points of a framework that v0 does not read | D79, D106 | A pattern is a small unit inside a reader, with its own example ([The patterns](/spec/03c-patterns.md)). The general entry `entry points of frameworks with no pattern` says so. |
| Routes of `worker::Router` | The routes that a Worker declares with `worker::Router` | D129 | Done in `0.1.0-alpha.11`: the pattern `worker-router` reads them, with the interface type `rest` (D364, [The Rust patterns](/spec/04d-rust-patterns.md)). |
| UTCP patterns | The entry points of UTCP | D106 | UTCP has no fixed pattern, so v0 has none, and the map says `UTCP entry points` (D106). The interface type `utcp` is already in the closed list (D111), so a pattern adds no new value. |
| MCP and UTCP in Go | The MCP tools and UTCP entry points of a Go package | D106 | v0 has no such Go pattern ([The Go patterns](/spec/05c-go-patterns.md)). The interface types exist. |
| A pattern as data | A pattern written as data, not as code | D79 | Each pattern gets the parsed files of one unit and gives items with a label and a place ([The patterns](/spec/03c-patterns.md)). That interface does not depend on how the pattern is written. |

## Forms of the tool and agents

| Thing | What it is | Named by | The door that v0 keeps open |
| --- | --- | --- | --- |
| An MCP server | A thin layer for agents on the same binary | D57 | Each command can print JSON (D57). `ikarita map --json --dry-run` gives the whole map data, with `format`. |
| An editor extension | The map inside an editor | named as later during the design | The same JSON, and the page of `open`, which works with each editor. |
| A mode of `open` that refreshes | The page shows the new map when the code changes | named as later during the design | The view and the data are separate: the page reads its data from one block, and the share service uses the same view with no data (D84). |
| Export to other tools | A model for LikeC4, Structurizr or another viewer | D27 | The map data has one documented format with a version ([The map data](/spec/02c-map-data.md)). An export reads it. |
| A hook of an agent tool | A hook of an agent tool (for example Claude Code) that runs `map` | named as later during the design | `ikarita map` works with no git hook. Such a hook only calls it. |
| How ikarita keeps improving | The loop that finds the improvements | D20 | Not designed. v0 gives the inputs: the skill is inside the binary, so one new version improves both (D60); the map names each gap in "What the map did not look for" (D46); an example repository is the unit of a contribution (D77, D79). The tool uses the network only for `share` and `unshare` (D84), so a loop must never send data from the computer of a developer by itself. |

## Freshness

| Thing | What it is | Named by | The door that v0 keeps open |
| --- | --- | --- | --- |
| A CI job file for other hosts | A job file for a host that is not GitHub | D107 | `ikarita check` is the whole guard (D68). Each CI that installs the tool in the version of the map and runs `check` works ([Freshness: the CI job and the versions](/spec/11c-freshness-ci.md)). |
| A repair by CI, as an option | CI commits the new map, for teams that merge only on GitHub | named as later during the design | v0 CI does not repair (D68). The repair `ikarita map` and one commit works on each computer. |
| A hook after a rebase | The map is made again after each pick of a rebase | D107, D120 | In a rebase `post-commit` does nothing, and the hook never replaces a commit there (D120, [Freshness: the hooks](/spec/11a-freshness-hooks.md)); the guard catches an old map. Each run of the tool repairs the hooks, so a new version can add a hook with no step for the developer (D70). With `core.hooksPath`, the check of the hooks names each line to add (D121, [Freshness: the setup](/spec/11b-freshness-setup.md)). |

## The interactive page

| Thing | What it is | Named by | The door that v0 keeps open |
| --- | --- | --- | --- |
| A search in the tree | Find a part by its name in the tree | D107 | The tree lists all parts ([The tree and the path](/spec/12d-page-tree-path.md)). |
| "May be affected" in the tree | The mark in the rows of the tree | D107 | The tree of v0 shows new, changed and removed. The change data already has the mark for each part. |
| A narrow window | A layout for a window under 1280 × 800 | D107 | Built: [The page on a phone](/spec/12h-page-narrow.md) (D1116). A page in a file keeps its minimum width ([The interactive page](/spec/12a-interactive-page.md)). |
| The font file inside the page | Inconsolata inside the page | D98, D107 | The page names the font and uses the monospace font of the computer when it is not installed (D98). |
| Clearer words for "used by" and "uses" | Words that a reader understands faster | named as later during the design | The words are in the view only; the map data has no word. |

## Sharing

| Thing | What it is | Named by | The door that v0 keeps open |
| --- | --- | --- | --- |
| The private link for a company team | A link that only the signed-in members of one team can open | D90 | Each share is one item with its own identifier, and the form of the link does not change (D90). A check of the reader can be added at the routes that give a share, with no change of the link, the lock or the tool ([The share service: safety and own hosting](/spec/14f-share-service-safety.md)). It needs accounts, teams, a database and a sign-in (D90). |
| A link to the current state of a branch | A link that always shows the newest map of a branch | named as later during the design | A link of `/s/` always opens a fixed snapshot (D80), and its meaning never changes. A live link needs an owner, so an account, and a different form of address. |
| Comments and live work together | People write comments on a shared map | D23 | v0 sharing is read-only (D23). The share service has no account and no database in v0 (D86). |
| A stricter limit of requests | One limit over all locations of Cloudflare | named as later during the design | The limits are rate limiting bindings ([The share service](/spec/14b-share-service.md)). A Durable Object can replace them with no change of the API. |

## Platforms and scale

| Thing | What it is | Named by | The door that v0 keeps open |
| --- | --- | --- | --- |
| Windows | The tool on Windows | D108 | The file names of the committed map avoid the names that Windows reserves ([The committed map](/spec/09a-committed-map.md)), so a repository with a map can be cloned there. The hook scripts are POSIX `sh`. |
| Homebrew | An installation with Homebrew | D108 | Each release has binaries on GitHub Releases (D108), which a formula can use. |
| Views across repositories | One view of several repositories | D11 | A stable name contains no name of a repository or of the product ([The stable names](/spec/02d-stable-names.md)), and the committed map has no name of the repository (D69). A later view can add the repository outside the stable name. |

# Out of scope of ikarita

These are not ikarita, now or later. A builder must not build them:

- The agent-to-agent product direction of the owner: it is context only.
- A fork of an existing tool, or an existing tool as the engine (D24).
- A model for a different viewer as the way to draw the map (D26, D27);
  an export is later, but ikarita always draws its own views.
- A framework of rules that agents obey in each repository (D10).
- A desktop app; the browser page is the view.
- A hosted service that makes the map. The share service only stores
  locked snapshots (D83).

# The rules that protect the doors

Each rule is owned by the file in the second column. A builder must keep
each one exactly.

| Rule | Owner |
| --- | --- |
| The map data has `format`. Each change of its shape or meaning adds 1. A program refuses a `format` that it does not know. | [The map data](/spec/02c-map-data.md) |
| Each page of `docs/ikarita/` has `x-ikarita-format`, which goes up at each change of the format of a page (D113). | [The committed map](/spec/09a-committed-map.md) |
| The version of a map only goes up: an older tool does not write a newer map. | [Freshness: the CI job and the versions](/spec/11c-freshness-ci.md) |
| The snapshot has `snapshot`, which goes up at each change of the snapshot. | [Sharing](/spec/14a-sharing.md) |
| The layout of the locked bytes is `IKS1`. A change is a new layout (`IKS2`), and the view of a version unlocks each layout that it can write. | [The lock](/spec/14d-share-lock.md) |
| The share service has the API version 1. A change is `/api/v2/`, and version 1 keeps working. The view of each released version is kept and never changed (D84). | [The share service](/spec/14b-share-service.md) |
| The form of the link is `<service>/s/<id>#k=<key>&<position>` (D88, D90). | [Sharing: the snapshot and the link](/spec/14a-sharing.md) |
| The page ignores an unknown key of the position and shows the structure view for an unknown view. | [The position](/spec/12f-page-position-keys.md) |
| A stable name contains no name of the product, and has a prefix for each kind. | [The stable names](/spec/02d-stable-names.md) |
| The map data holds machine values; the words are only in the views. | [The parts](/spec/02a-parts.md) |
| A new reader goes after the readers of v0, and all old examples must pass. | [Adding a reader](/spec/03b-example-repositories.md) |
| The cache of a map is in a folder for each version of the tool, with its own version field. | [The compared point](/spec/13a-compared-point.md) |
| The hook script carries its version, and each run of the tool repairs the hooks (D70). | [Freshness: the setup](/spec/11b-freshness-setup.md) |
| The skill carries the version of the tool in its mark. | [The skill](/spec/15-skill.md) |
| The name of the product is defined in one place in the code (D30, D62). | [The repository of ikarita](/spec/16a-repository.md) |

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D9 | Parts (the function level) |
| D10, D21, D32, D52, D54 | The goal after v0 |
| D11 | Platforms and scale |
| D17, D25, D74–D79 | Sources and readers |
| D20 | Forms of the tool and agents |
| D23, D80, D86, D90 | Sharing |
| D24, D26 | Out of scope of ikarita |
| D27, D57 | Forms of the tool and agents; Out of scope of ikarita |
| D29, D37, D38, D39 | Views |
| D30, D62 | The rules that protect the doors |
| D31, D33, D35 | Parts |
| D34, D45, D46, D48 | Relations |
| D68, D70, D107, D120, D121 | Freshness |
| D84, D88, D113 | The rules that protect the doors |
| D98, D107 | The interactive page |
| D106, D111 | Sources and readers |
| D108 | Platforms and scale |
| D129 | Sources and readers (`worker::Router`) |

# Related

- [The map data](/spec/02c-map-data.md)
- [The content of a part](/spec/02b-part-content.md)
- [The stable names](/spec/02d-stable-names.md)
- [Adding a reader](/spec/03b-example-repositories.md)
- [The committed map](/spec/09a-committed-map.md)
- [The core: the join](/spec/07e-core-join.md)
- [Freshness: the hooks](/spec/11a-freshness-hooks.md)
- [Freshness: the setup](/spec/11b-freshness-setup.md)
- [Freshness: the CI job and the versions](/spec/11c-freshness-ci.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The position](/spec/12f-page-position-keys.md)
- [The share service](/spec/14b-share-service.md)
- [The share service: safety and own hosting](/spec/14f-share-service-safety.md)
- [Sharing: the snapshot and the link](/spec/14a-sharing.md)
- [The lock](/spec/14d-share-lock.md)
- [The skill](/spec/15-skill.md)
