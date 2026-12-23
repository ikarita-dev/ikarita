---
type: Spec
title: "ikarita v0 spec — the words"
description: "Gives each word that the spec uses for the things on the map and for the things that a developer installs, with its exact meaning, the words to avoid, and the other words that one spec file defines."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-23T19:15:49+09:00" }
---

This file gives the words of the spec. Each spec file uses these words
with exactly this meaning. The code, the messages, the help texts, the
committed map, the page and the skill use the same words. A word in the
column "Avoid" is never used for the thing, in the spec or in a text of
the tool.

A technical name of a different tool keeps its name: a "Cargo dependency",
a "Mermaid node", a CSS property, a field name of the map data.

# The words of ikarita

| Word | Meaning | Avoid |
| --- | --- | --- |
| Map | The picture of one repository that ikarita draws from the code. | diagram (a diagram is one drawing of the map), architecture document |
| Part | One box on the map. A part can contain other parts. | component, node, element, block |
| Role | What a part is for, the same in each language: an app, a part inside an app, data, an outside service or a job. The core and the views know only the role of a part. A library is an app too. | type, category, layer |
| Kind | What sort of thing a part is in its language. The box shows its word: crate, module, Go module, Go package, or the type of a data store. | type, category, level name |
| Open | To go from a part to the parts inside it. | zoom, drill down, expand |
| Stable name | The permanent name of a part, made from its kind and its path in the code. Two points in time show the same part when the stable name is the same. | id, key, identifier |
| Output | What a crate or a Go package produces: a library, a binary, a Worker or a desktop app. | target, artefact, role |
| Tag | A short label on a part that names an important third-party library that it uses, for example "axum". A third-party library is not a part. | dependency box, badge |
| View | One way to draw the map to answer one question. All views show the same parts in the same places. | diagram, mode, layer, perspective |
| Structure view | The view that shows the parts of one level as they are now. | architecture diagram, overview |
| Change view | The structure view with a colour on each part that is new, changed or removed since a chosen point in time. | diff, history |
| Impact view | The structure view with a colour on the parts related to one part that the reader selected. | blast radius, dependency view |
| Card | The detail of one selected part: its name, kind, output, what it does, its tags, entry points and pages, its neighbours, and the link to its code. The card is small, over the right side of the map, or large, over the stage. | pane, panel, tooltip, sidebar, detail page |
| Uses | The one relation between two parts in v0. A uses B when the code of A names B: a Cargo dependency, a Go import, a `use` line or a path in Rust code, or the name of a binding. Seen from B, the same relation is "used by". | depends on, calls, imports, references, impacts |
| Exact relation | A relation that comes from a fact with no doubt, such as a Cargo dependency or a Go import. The view draws it as a solid line. | confirmed, verified, hard |
| Approximate relation | A relation found by a parse of the text of the code, without a type-check. The view draws it as a dashed line. | inferred, guessed, soft, heuristic |
| Direct, indirect | A uses B directly when the code of A names B. A uses C indirectly when A uses a part that uses C, through one step or more. | transitive, upstream, downstream |
| May be affected | The mark in the change view on a part that directly uses a changed part, and on a data store that a changed part uses; not on a folder of files that a changed part only reads (D546). | impacted, broken, at risk |
| Neighbour | A part that a given part uses, or a part that uses it. | dependency (one direction only), related part |
| Group | A set of parts with a name that is not in the code. A person or a language model chooses the name. Groups are not in v0. A part that contains parts is not a group. | area, cluster, layer, domain |
| Description | The text that says what a part does. In v0 it is the doc comment of the part in the code. For a Go module it is the doc comment of the package in its root folder. | summary, explanation, docstring, documentation |
| Data store | A part that holds data and is declared in configuration, not in Rust or Go code. For example a D1 database or an R2 bucket. | database (a database is one kind of data store), resource |
| Entry point | One place where a request from outside enters a part: a REST route, an MCP tool, a CLI command, a Worker handler or a desktop command. An entry point is not a part. It is listed on the part that owns it. | endpoint, handler, door |
| Interface type | The family of an entry point: REST, MCP, UTCP, CLI, Worker or Desktop. "Worker" is for the handlers of a Cloudflare Worker. "Desktop" is for a command that the window of a desktop app calls. | protocol, channel |
| Tool | The command-line program that reads the code, writes the map, checks it and opens the interactive page. It is one binary and it uses no language model. | app, engine, framework, generator |
| Skill | The text that tells an agent how to use the tool. It has no logic of its own, and it is inside the binary of the tool. | plugin, agent, framework, rule |
| Reader | The code inside the tool that reads one type of thing in a repository and gives facts to the core. v0 has three readers: Rust, Go and Wrangler. A reader gives facts only; it never draws and never writes a file. | plugin, adapter, extractor, language support, parser |
| Pattern | A small unit inside a reader that finds the entry points of one framework, for example the routes of one web framework. | rule, matcher, query, plugin |
| Core | The part of the tool that is not a reader. It joins the facts of all readers into one map, draws the views, writes the files and runs the check. | engine, framework, kernel |
| Committed map | The markdown pages of the map in the folder `docs/ikarita/` of a repository. The committed map of a commit is the map of the code in that commit. | generated docs, architecture document, snapshot |
| Check | The comparison of the committed map with the map that the code gives. It fails when they are different. | lint, validation, test |
| Interactive page | The one page, with everything inside it, that shows all three views in a browser. The tool writes it; no server is behind it. | dashboard, web app, viewer, site |
| Snapshot | The map of one moment, as the interactive page of the developer showed it. A snapshot never changes. | export, backup, live view, copy |
| Position | The view, the open part and the selected part that a reader looks at. The position is text in the address of the page. | state, location, deep link, route |
| Shared link | A web address that opens a snapshot in a browser, at a position. Each person who has the complete link can open it. It stops after a time limit. | permalink, public link, URL |
| Share service | The service that stores locked snapshots and gives the view for a shared link. It cannot read a snapshot. | server, backend, cloud, hosted version |
| Private link | A shared link that only the signed-in members of one team can open. It is not in v0. | team link, protected link, secret link |
| Level | The parts that the map shows together: the top parts of the repository, or the parts inside one open part. | layer, depth, zoom level |
| Tree | The list of all parts of the repository at the left of the interactive page. A part is under the part that contains it. | sidebar, explorer, outline, navigation |
| Path | The names at the top of the interactive page: the open part and the parts that contain it. Each name is a link to its level. | breadcrumb, trail, back button |
| Line | The drawing of one relation between two parts, with an arrow head at the used part. | edge, connector, arrow, link |
| Frame | The border around the parts of an open level. The box of the open part is at its top. The related outside parts are outside it. | container, group, boundary, panel |
| Mark | What a view puts on a part or a line to say its state: new, changed, removed, may be affected, used by or uses. A mark has a colour, a sign and a word. | highlight, badge, status, colour |
| Ground | The set of colours of the interactive page. There are two: ink, which is dark, and paper, which is light. | theme, mode, skin |
| Bar | The area at the top of each page. The name "ikarita" is at its left end and the switch of the ground is at its right end. | toolbar, navbar, top menu |
| Aside | The area at the left of each page, for the navigation of that page. On the interactive page it holds the tree. | sidebar, menu, drawer |
| Stage | The area of a page that shows the content. On the interactive page it shows the map. | canvas, viewport, main area |
| Top part | The part of level 1 that contains a given part, or the part itself when it is on level 1. | root part, owner, unit |
| Point | The unit of a length in the picture of a level. The page scales the picture, so a point is not always one pixel of the screen. | pixel, unit |
| Level of now | The level that a part of now is on. For a part that exists only in the compared map, the level of now that contains its box. | current level, live level |
| Home | Where the interactive page starts: level 1 of the map, in the structure view, with no part selected. When level 1 has only one code part, that part is open. A click on the name "ikarita" goes there. | start page, landing page, dashboard |

# Words with a second meaning

Some words also have a plain meaning. The context always tells which:

- **Path** is also the path of a file (`crates/shop-api/src/lib.rs`).
- **Line** is also a line of a text file (`orders.rs:52`).
- **Page** is also a page of the committed map (`crate/shop-api.md`), and
  an item "page" of a part: a template that a part renders (an Askama
  template), listed with the entry points.
- **The view** (of the share service, of a version) is also the code of
  the page without data: its HTML, style and script (D84).

# Other words of the spec

One spec file defines each of these words, and the other files use it
with that meaning:

| Word | Meaning in one line | Defined in |
| --- | --- | --- |
| Box | The drawing of one part on a level. | [The places: boxes and rows](/spec/08a-places-rows.md) |
| Rank, band, row | The terms of the places of the boxes of a level. | [The places: boxes and rows](/spec/08a-places-rows.md) |
| Machine value | The fixed text of a value in the map data (`desktop-app`); the word is only in a view. | [The parts](/spec/02a-parts.md) |
| Code part | A part that is not a data store. | [The parts](/spec/02a-parts.md) |
| Unit | One crate or one Go package, as a pattern gets it. The spec uses "unit" with no other meaning. | [The patterns](/spec/03c-patterns.md) |
| Now | The map of the tree that the command reads; for `open` and `share`, the map of the working folder, with the changes that are not committed. | this file; [The compared point](/spec/13a-compared-point.md) gives how the tool reads it |
| Compared point | The commit that the change view compares with now. | [The compared point](/spec/13a-compared-point.md) |
| Look | One record of an `open`, for the default compared point. | [The compared point](/spec/13a-compared-point.md) |
| Map files, foreign file | The files that the tool writes in `docs/ikarita/`; each other file there. | [The committed map](/spec/09a-committed-map.md) |
| The guard | The CI job that runs `ikarita check`. | [Freshness: the hooks](/spec/11a-freshness-hooks.md) |
| KB, KiB, MiB | 1 KB is 1000 bytes; 1 KiB is 1024 bytes; 1 MiB is 1048576 bytes. | [The overview](/spec/01a-overview.md) |

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D32 | The words (part, kind) |
| D204 | The words (role) |
| D30, D62 | The introduction (the name of the product) |

# Related

- [The overview](/spec/01a-overview.md)
- [The parts](/spec/02a-parts.md)
- [The places: boxes and rows](/spec/08a-places-rows.md)
- [The committed map](/spec/09a-committed-map.md)
- [The patterns](/spec/03c-patterns.md)
- [The core: the join](/spec/07e-core-join.md)
- [The compared point](/spec/13a-compared-point.md)
