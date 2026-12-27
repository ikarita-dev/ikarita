---
type: Glossary
title: ikarita glossary
description: The words ikarita uses for the things on its map. Each term is added when the owner confirms it.
tags: [ikarita, glossary]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-27T21:25:00+09:00" }
verified: { by: "human:adusingi", at: "2026-12-13T10:29:16+09:00" }
---

# ikarita

ikarita draws the architecture of one repository as a map. These are the
words for the things on that map, and for the things that a developer
installs. "ikarita" is the Kinyarwanda word for "map" (D62). The working
name before it was "archiframe" (D30).

## Language

**Map**:
The picture of one repository that ikarita draws from the code.
_Avoid_: Diagram (a diagram is one drawing of the map), architecture document

**Part**:
One box on the map. A part can contain other parts.
_Avoid_: Component, node, element, block

**Role**:
What a part is for, the same in each language: an app, a part inside an app,
data, an outside service or a job. The core and the views know only the role
of a part. A library is an app too.
_Avoid_: Type, category, layer

**Kind**:
What sort of thing a part is in its language. The box shows its word: crate,
module, Go module, Go package, or the type of a data store.
_Avoid_: Type, category, level name

**Open**:
To go from a part to the parts inside it.
_Avoid_: Zoom, drill down, expand

**Stable name**:
The permanent name of a part, made from its kind and its path in the code.
Two points in time show the same part when the stable name is the same.
_Avoid_: Id, key, identifier

**Output**:
What a crate or a Go package produces: a library, a binary, a Worker or a
desktop app.
_Avoid_: Target, artefact, role

**Tag**:
A short label on a part that names an important third-party library it uses,
for example "axum". A third-party library is not a part.
_Avoid_: Dependency box, badge

**View**:
One way to draw the map to answer one question. All views show the same
parts in the same places.
_Avoid_: Diagram, mode, layer, perspective

**Structure view**:
The view that shows the parts of one level as they are now.
_Avoid_: Architecture diagram, overview

**Change view**:
The structure view with a colour on each part that is new, changed or removed
since a chosen point in time.
_Avoid_: Diff, history

**Impact view**:
The structure view with a colour on the parts related to one part that the
reader selected.
_Avoid_: Blast radius, dependency view

**Station**:
A part that a request passes in an app: the way in, the code that answers, the
data, the page, and the files for the browser.
_Avoid_: Step, stage, node, layer

**Way in**:
The file or the folder that gives the routes of an app.
_Avoid_: Router, entry point (an entry point is one route or one command)

**Quiet box**:
The small box of a top folder that no request passes. It says why the folder
has no part on the map, or how much is in it.
_Avoid_: Ghost, placeholder, left-out folder

**Card**:
The detail of one selected part: its name, kind, output, what it does, its
tags, entry points and pages, its neighbours, and the link to its code.
The card is small, over the right side of the map, or large, over the
stage. A **folded** card is one line, so that a person sees what is behind it.
_Avoid_: Pane, panel, tooltip, sidebar, detail page

**Uses**:
The one relation between two parts in v0. A uses B when the code of A names
B: a Cargo dependency, a Go import, a `use` line or a path in Rust code, or
the name of a binding. Seen from B, the same relation is "used by".
_Avoid_: Depends on, calls, imports, references, impacts

**Exact relation**:
A relation that comes from a fact with no doubt, such as a Cargo dependency
or a Go import. The view draws it as a solid line.
_Avoid_: Confirmed, verified, hard

**Approximate relation**:
A relation found by a parse of the text of the code, without a type-check.
The view draws it as a dashed line.
_Avoid_: Inferred, guessed, soft, heuristic

**Direct, indirect**:
A uses B directly when the code of A names B. A uses C indirectly when A
uses a part that uses C, through one step or more.
_Avoid_: Transitive, upstream, downstream

**May be affected**:
The mark in the change view on a part that directly uses a changed part, and
on a data store that a changed part uses. A content folder and a static
folder do not get it from the code that reads them.
_Avoid_: Impacted, broken, at risk

**Neighbour**:
A part that a given part uses, or a part that uses it.
_Avoid_: Dependency (one direction only), related part

**Group**:
A set of parts with a name that is not in the code. A person or a language
model chooses the name. Groups are not in v0. A part that contains parts is
not a group.
_Avoid_: Area, cluster, layer, domain

**Description**:
The text that says what a part does. In v0 it is the doc comment of the part
in the code. For a Go module it is the doc comment of the package in its
root folder. A content folder and a static folder have facts in its place.
_Avoid_: Summary, explanation, docstring, documentation

**Data store**:
A part that holds data and is declared in configuration, not in Rust or Go
code. For example a D1 database or an R2 bucket.
_Avoid_: Database (a database is one kind of data store), resource

**Content folder**:
A folder of files that the code reads while the app runs: lessons, articles,
data files. It is a part that holds data, on the first picture. A data store
is a place declared in configuration; a content folder is not.
_Avoid_: Data store, assets, documents

**Static folder**:
A folder that a website sends to the browser as it is: fonts, pictures, text
files. It is a part inside the app that serves it.
_Avoid_: Public folder, assets

**Entry point**:
One place where a request from outside enters a part: a REST route, an MCP
tool, a CLI command, a Worker handler or a desktop command. An entry point
is not a part. It is
listed on the part that owns it.
_Avoid_: Endpoint, handler, door

**Interface type**:
The family of an entry point: REST, MCP, UTCP, CLI, Worker or Desktop.
"Worker" is for the handlers of a Cloudflare Worker. "Desktop" is for a
command that the window of a desktop app calls.
_Avoid_: Protocol, channel

**Tool**:
The command-line program that reads the code, writes the map, checks it and
opens the interactive page. It is one binary and it uses no language model.
_Avoid_: App, engine, framework, generator

**Skill**:
The text that tells an agent how to use the tool. It has no logic of its
own, and it is inside the binary of the tool.
_Avoid_: Plugin, agent, framework, rule

**Reader**:
The code inside the tool that reads one type of thing in a repository and
gives facts to the core. v0 has three readers: Rust, Go and Wrangler. A
reader gives facts only; it never draws and never writes a file.
_Avoid_: Plugin, adapter, extractor, language support, parser

**Pattern**:
A small unit inside a reader that finds the entry points of one framework,
for example the routes of one web framework.
_Avoid_: Rule, matcher, query, plugin

**Core**:
The part of the tool that is not a reader. It joins the facts of all readers
into one map, draws the views, writes the files and runs the check.
_Avoid_: Engine, framework, kernel

**Committed map**:
The markdown pages of the map in the folder `docs/ikarita/` of a
repository. The committed map of a commit is the map of the code in that
commit.
_Avoid_: Generated docs, architecture document, snapshot

**Check**:
The comparison of the committed map with the map that the code gives. It
fails when they are different.
_Avoid_: Lint, validation, test

**Interactive page**:
The one page, with everything inside it, that shows all three views in a
browser. The tool writes it; no server is behind it.
_Avoid_: Dashboard, web app, viewer, site

**Snapshot**:
The map of one moment, as the interactive page of the developer showed it.
A snapshot never changes.
_Avoid_: Export, backup, live view, copy

**Position**:
The view, the open part and the selected part that a reader looks at. The
position is text in the address of the page.
_Avoid_: State, location, deep link, route

**Shared link**:
A web address that opens a snapshot in a browser, at a position. Each
person who has the complete link can open it. It stops after a time limit.
_Avoid_: Permalink, public link, URL

**Share service**:
The service that stores locked snapshots and gives the view for a shared
link. It cannot read a snapshot.
_Avoid_: Server, backend, cloud, hosted version

**Private link**:
A shared link that only the signed-in members of one team can open. It is
not in v0.
_Avoid_: Team link, protected link, secret link

**Level**:
The parts that the map shows together: the top parts of the repository, or
the parts inside one open part.
_Avoid_: Layer, depth, zoom level

**Tree**:
The list of all parts of the repository at the left of the interactive
page. A part is under the part that contains it, and the parts of level 1
are under the folders of the repository that hold them (D167).
_Avoid_: Sidebar, explorer, outline, navigation

**Path**:
The names at the top of the interactive page: the open part and the parts
that contain it. Each name is a link to its level.
_Avoid_: Breadcrumb, trail, back button

**Line**:
The drawing of one relation between two parts, with an arrow head at the
used part.
_Avoid_: Edge, connector, arrow, link

**Frame**:
The border around the parts of an open level. The box of the open part is
at its top. The related outside parts are outside it. From
`0.1.0-alpha.6` a small head names the open folder or part in its top-left
corner, and the path row is above it (D257).
_Avoid_: Container, group, boundary, panel

**Folder box**:
A box for a folder of the repository that holds two or more Apps or
folder boxes (D250). It is not a part: it has no kind and no stable name,
only the name `dir:<path>`. A click on `N inside ›` opens its picture.
_Avoid_: Group, cluster, package

**Path row**:
The first row of each picture: the boxes of the path from the repository
to the open folder or part, joined by the grey line "contains" (D257).
_Avoid_: Breadcrumbs, trail

**Mark**:
What a view puts on a part or a line to say its state: new, changed,
removed, may be affected, used by or uses. A mark has a colour, a sign and
a word.
_Avoid_: Highlight, badge, status, colour

**Ground**:
The set of colours of the interactive page. There are two: ink, which is
dark, and paper, which is light.
_Avoid_: Theme, mode, skin

**Bar**:
The area at the top of each page. The name "ikarita" is at its left end
and the switch of the ground is at its right end.
_Avoid_: Toolbar, navbar, top menu

**Description file**:
A file in `docs/ikarita/descriptions/` that holds the descriptions of the
parts of one App, outside the code files. People and agents write it with
`ikarita describe` or in the card of `ikarita open`.
_Avoid_: Metadata file, sidecar

**Entry**:
The text of one part in a description file, with who wrote it, when, for
which commit, and a hash of the code that it describes.
_Avoid_: Record, annotation

**Aside**:
The area at the left of each page, for the navigation of that page. On the
interactive page it holds the tree.
_Avoid_: Sidebar, menu, drawer

**Stage**:
The area of a page that shows the content. On the interactive page it
shows the map.
_Avoid_: Canvas, viewport, main area

**Top part**:
The part of level 1 that contains a given part, or the part itself when it
is on level 1.
_Avoid_: Root part, owner, unit

**Point**:
The unit of a length in the picture of a level. The page scales the
picture, so a point is not always one pixel of the screen.
_Avoid_: Pixel, unit

**Level of now**:
The level that a part of now is on. For a part that exists only in the
compared map, the level of now that contains its box.
_Avoid_: Current level, live level

**Home**:
Where the interactive page starts: level 1 of the map, in the structure
view, with no part selected. When level 1 has only one code part, that part
is open. A click on the name "ikarita" goes there.
_Avoid_: Start page, landing page, dashboard

**Station**:
A part that a request passes in an App: the way in, the code that answers,
the data, the page, the browser files, the store (33a).
_Avoid_: Layer, tier, step

**Way in**:
The file or the folder that gives the routes of an App, for example
`config/routes.php` (33a).
_Avoid_: Router, gateway, entry

## Related

- [Brief](/brief.md)
- [What form does the tool take?](/wayfinder/tickets/11-what-form-does-the-tool-take.md)
- [How is freshness enforced?](/wayfinder/tickets/10-how-is-freshness-enforced.md)
- [How is a view shared with a team?](/wayfinder/tickets/15-how-is-a-view-shared-with-a-team.md)
- [How does a contributor add a language?](/wayfinder/tickets/13-how-does-a-contributor-add-a-language.md)
- [What is a part on the map?](/wayfinder/tickets/06-what-is-a-part-on-the-map.md)
