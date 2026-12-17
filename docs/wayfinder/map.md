---
type: Map
title: Wayfinder map — the route to the ikarita spec
description: The index of the design effort. It names the destination, lists the decisions made, and holds what is not yet specified and what is out of scope. Open tickets are found in the tickets directory, not listed here.
tags: [ikarita, wayfinder, map]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-17T12:42:22+09:00" }
verified: { by: "human:adusingi", at: "2026-12-13T10:29:16+09:00" }
---

## Destination

A **spec for ikarita v0** that an agent can build from: a tool that gives a
developer a graphic, always-current view of one Rust or Go repository, and
answers the four questions of the [Brief](/brief.md) — what the architecture
is now, what each part does, what changed, and what each part impacts. The
spec also names the goal after v0: the same depth for the developer, plus
readers who know software but do not write code daily.

## Notes

- **Domain.** Developer tooling: architecture extraction and visualisation for
  Rust and Go repositories.
- **Start from.** The [Brief](/brief.md) and the
  [confirmed decisions](/decisions.md) (D1–D213; a row says when the owner has not confirmed it). They are settled;
  do not reopen them without the owner.
- **Name.** The product has the name "ikarita" (D62). Until 2026-12-12 the
  working name was "archiframe". The name appears in four
  places of the product only: the name of the command, the folder
  `docs/ikarita/`, the CI job file (D70, D71) and the address of the share
  service under `ikarita.dev` (D88). The code defines each in one place.
- **Plan, do not build.** Every ticket resolves a decision. Nothing is built
  except the rough artefacts of a prototype ticket.
- **Pace.** Ask the owner a few questions at a time. Restate the shared
  understanding in plain words and get it confirmed before the next round. A
  tool the owner names as an example is not a requirement.
- **Roles.** The lead agent acts as CTO: it gives the owner a clear
  recommendation, with reasons, on each decision, including whether ikarita
  is best as a framework, a skill, or both. The owner decides.
- **Workers.** Every worker agent (research and other background work) runs on
  Opus 5.5 at medium effort.
- **Language.** Write to the owner in Simplified Technical English.
- **Skills.** Grilling tickets use the grilling and domain-modeling skills.
  Research tickets use the research skill. Every file follows OKF v0.3.
- **Tracker convention.** The map and its tickets are OKF concepts in this
  bundle. The map is `type: Map`. A ticket is `type: Ticket` in
  `/wayfinder/tickets/NN-<slug>.md`, with `x-wayfinder-type`
  (`research`, `prototype`, `grilling`, `task`), `x-wayfinder-status`
  (`open`, `claimed`, `resolved`, `out-of-scope`) and
  `x-wayfinder-blocked-by: ["NN"]` in its frontmatter, not in body lines. In
  OKF v0.3 the key `status` has a different meaning, so a ticket does not
  use it. A ticket is unblocked when every ticket in
  `x-wayfinder-blocked-by` is `resolved`.
  The frontier is the tickets that are `open` and unblocked; the lowest number
  goes first. To resolve a ticket, append the answer under `## Answer`, set
  `x-wayfinder-status: resolved`, and add one line to "Decisions so far"
  below.
- **Research findings.** Each research ticket's findings were a file on a
  branch `research/<name>`. On 2026-12-13 the owner put the four notes in
  `/research/`; the ticket's answer carries the gist.
- **Record.** Add a line to [log.md](/log.md) for each resolved ticket.
- **Branches.** Each session starts a new branch from `development`, named
  `docs/<ticket-slug>`. It commits locally when the ticket is resolved, then
  asks the owner before it merges into `development` and before it deletes
  the branch. After each merge that the owner approves, `development` and
  `main` are pushed with no new question; `main` follows `development`. A
  ticket branch is never pushed.
- **Dates.** The date of the last change of a file is
  `generated: { by, at }` on one line, with the time of Japan (`+09:00`).
  Set it in the same edit when the meaning of a file changes.
- **Log.** In [log.md](/log.md) the newest date is first. A new entry goes
  at the end of the section of its date.
- **Who made a file.** `generated.by` names the one actor that wrote the
  current text. The owner's part is `verified` with `human:adusingi`: on
  each file whose content the owner confirmed (the brief, the decisions,
  the glossary, this map and the answers of the tickets), and on the spec
  when the owner accepts it.
- **Public repository.** Since 2026-12-12 the repository is public at
  `github.com/ikarita-dev/ikarita`, with the branches `main` and
  `development`. The research branches stay local. Do not write private
  facts of the owner, or the names of the owner's other repositories, into
  a file.

## Decisions so far

<!-- one line per resolved ticket: the ticket title as a link, then a one-line gist -->

- [What do existing tools already do?](/wayfinder/tickets/01-what-do-existing-tools-already-do.md): no tool answers the four questions for Rust and Go; code graphs for agents are the closest family; six gaps remain, among them the "last looked" marker and a map that fails CI when stale.
- [What can be extracted from a Rust repository?](/wayfinder/tickets/02-what-can-be-extracted-from-a-rust-repository.md): crates, their dependencies, Worker bindings, doc comments and the module tree are cheap and exact; `use` relations and call graphs need a type-check on unstable formats; no tool finds entry points, each framework needs a syntax pattern.
- [What can be extracted from a Go repository?](/wayfinder/tickets/03-what-can-be-extracted-from-a-go-repository.md): packages, imports, `main` packages and doc comments are cheap and exact; types and call graphs need a type-check; routes, commands and MCP tools need pattern matching.
- [Which tools can draw an interactive architecture view?](/wayfinder/tickets/04-which-tools-can-draw-an-interactive-architecture-view.md): GitHub draws only Mermaid in markdown and runs no script, so the markdown view is static; the interactive view needs its own page, and hand-written SVG with vanilla JavaScript or Cytoscape.js fit the owner's stack.
- [Build or adopt?](/wayfinder/tickets/05-build-or-adopt.md): a new core with its own model and its own views; v0 stands only on the cheap and exact extraction layer (`cargo metadata`, `go list`, a parse, the Wrangler configuration); no fork, no engine, no external viewer; Mermaid for the markdown view (D24–D27). Also decided: each part and relation links to the code in v0 (D28); the flow view is after v0 (D29).
- [What is a part on the map?](/wayfinder/tickets/06-what-is-a-part-on-the-map.md): the map is a tree of parts that the reader opens; parts in v0 are crates, Rust modules, Go modules, Go packages and Wrangler data stores; entry points and pages are lists on a part; each part has a stable name and an output; groups are not in v0 (D31–D37). The words are in the [Glossary](/glossary.md).
- [Which views does v0 show?](/wayfinder/tickets/07-which-views-does-v0-show.md): three views of one map (structure, change, impact) with each part in the same place; the interactive page has all three, the markdown has the structure view and a picture of the neighbours of each part; each part with parts inside has its own picture; a selected part shows a card; a change inside a part shows on the part (D38–D44).
- [What does impact mean?](/wayfinder/tickets/08-what-does-impact-mean.md): one relation, "A uses B", from four facts in the code; the impact view shows "used by" and "uses", direct and indirect; exact relations are solid lines and approximate relations are dashed; the change view also marks the parts that "may be affected"; the map says what it did not look for (D45–D51).
- [Who writes what each part does?](/wayfinder/tickets/09-who-writes-what-each-part-does.md): the description of a part is its doc comment in the code; a missing description is shown as missing; the card shows the age of a description; no text from a language model goes directly into the map in v0, an agent writes doc comments in the code (D52–D54).
- [What form does the tool take?](/wayfinder/tickets/11-what-form-does-the-tool-take.md): one command-line tool in Rust and one small skill inside it; the commands are `map`, `check`, `open` and `skill`; no configuration file, no build, no network, no partial map; `open` writes the interactive view as one page with no server (D55–D61).
- [Which licence?](/wayfinder/tickets/12-which-licence.md): the double licence `MIT OR Apache-2.0` for the tool, the skill text and the design record; the map of a repository belongs to its owner; a contributor gives their work under the same licence (D63–D65).
- [How is freshness enforced?](/wayfinder/tickets/10-how-is-freshness-enforced.md): the markdown map is committed in `docs/ikarita/`, in the same branch as the code; a git hook runs `map` at each commit and local merge; CI runs `check` as the guard and does not repair; the committed map depends only on the code; the first run sets up the folder, the hook and the CI job; no conflict in the map folder is solved by hand; the hook never stops a commit (D66–D73).
- [How does a contributor add a language?](/wayfinder/tickets/13-how-does-a-contributor-add-a-language.md): a language is one reader, Rust code inside the one binary; v0 has the readers Rust, Go and Wrangler; a reader gives facts only and the core does the other work; each reader comes with example repositories and the expected map; the core joins the facts of two readers by a shared name; an entry-point pattern of a framework is the small unit of contribution (D74–D79).
- [How is a view shared with a team?](/wayfinder/tickets/15-how-is-a-view-shared-with-a-team.md): a shared link opens a fixed snapshot, and the position is in the link; two ways to share, the page as a file and `ikarita share`; the share service (Rust on Cloudflare Workers with R2, same repository, same licence, own hosting possible) stores only locked map data and cannot read it; a link stops after 30 days by default; the links are under `ikarita.dev`; the private link for a company team is after v0 (D80–D90).
- [What does the map look like?](/wayfinder/tickets/14-what-does-the-map-look-like.md): ikarita draws the interactive page itself, with no outside library, and the tool calculates the places; the parts of a level are in rows; one form of line, in the accent colour; a tree of parts, a path and the open part on top, in a frame, show where the reader is; the card lies over the map; two grounds, ink and paper, with the look of the owner's identity; a mark is never a colour only; in the committed map the page of a level has the list of its parts by row, and the Mermaid picture only when the level is small; each page has a small header and no date; the card can become large; each page has the same bar, aside and stage; a click on "ikarita" goes home (D91–D104).
- The cut for v0 and the shape of the spec (no ticket; the owner decided at the start of the spec session): the spec is several files in `docs/spec/`, in a fixed reading order, and it contains each value itself; the entry-point patterns of v0 are fixed; v0 supports macOS and Linux; the automatic open applies only at the start and at home; the committed map has one page for each part (D105–D110).
- The rules that the tickets left for the spec, second round (no ticket): two more interface types, Worker and Desktop; the description of a Go module; the order of the items in the page of a part; one limit for each Mermaid picture; the colours of the marks and the strength of a line, from the accepted prototype; the name of a data store; the description of a crate; a module written inside a file is a part (D111–D118).
- A rule of the owner for the code of ikarita (no ticket): no file has more than 350 lines, with an exception up to 600 lines only when it is clearly the best for the code (D119).
- Freshness, after real runs of git (no ticket): at a merge, a cherry-pick or a revert the hook replaces the commit that git just made with the same commit plus the map; with a repository folder of hooks the tool writes no hook and warns at each run until the hooks call it; one case still gives a conflict in the map folder, and the repair is `ikarita map` and a commit (D120–D122).
- The rules that the lead proposed while the spec was drafted (no ticket; the owner confirmed all): the Mermaid limit, the Rust and Go and Wrangler rules, what makes a part changed, the places of removed parts, the change view and the impact view, the limits of the share service, the links to the code, the words of the interface, the skill folders, the file names of the map, the build order, and the version of the tool in the map (D123–D155).
- [What role does each part have?](/wayfinder/tickets/16-what-role-does-each-part-have.md): the map shows what runs the app, with five roles that are the same in each language (App, Inside an app, Data, Outside service, Job); inside a website each folder and each code file is a box; tree-sitter is the parser of the new readers; the first picture has closed folders and the real path, and the lines are curves that pass behind no box; releases are small, and the split in alpha.5 to alpha.8 is a proposal of the lead (D203–D213).

## Not yet specified

- **The mechanics of the change view.** Where the "last time the owner looked"
  marker lives, and how the comparison against any other point is computed and
  stored. A part now has a stable name to compare (D34). In v0 the change
  view is only in the interactive page (D40), and the marker is not in a
  committed file (D69).
- **The output inside a repository.** Which files ikarita writes, where,
  and in what format. OKF is a candidate: one part as one concept file, with
  links as the dependency graph. The interactive view is one page (D61).
  The markdown map is committed in `docs/ikarita/`, one file for each part
  (D66, D71, D72). Each page has a small header and no date, and the
  page of a level has the list of its parts by row (D100, D101). The
  order of the items in a page is decided (D113). One limit applies to
  each Mermaid picture (D114); the spec fixes its number after a test.
- **The details of the interactive page.** The exact strength of a line
  at rest (D93) and the exact colour of each mark are decided (D115). A
  search in the tree, the mark "may be affected" in the tree, the page in
  a narrow window and the font file inside the page are after v0 (D107).
- **Freshness after v0.** A CI job file for hosts other than GitHub, a hook
  of the agent tool that runs `map`, a repair by CI as an option, and what
  a hook does after a rebase (D107). Named on
  [ticket 10](/wayfinder/tickets/10-how-is-freshness-enforced.md).
- **Architecture that lives in configuration.** Cloudflare Worker bindings,
  databases, queues and external services are declared outside Rust and Go
  code. Data stores in the Wrangler configuration are parts in v0 (D33).
  How databases outside Cloudflare and external services are found and
  shown.
- **The place for the costly extraction layer.** v0 does not use
  rust-analyzer, rustdoc JSON or call graphs (D25). The design keeps a place
  for them as an optional source. What that place is. A reader as an
  outside program can use the same door (D75); it needs an answer for
  safety, because a hook runs the tool at each commit.
- **The relations that v0 does not find.** A call over the network (for
  example a command-line tool that calls a server), the SQL tables that a
  part reads or writes, and the path from a module to a data store through
  an internal module (D45). How later versions find them, and how sure they
  are.
- **How an agent uses the map.** In v0 an agent reads the markdown of the
  map and runs the tool with JSON output, and the skill tells it to do so
  (D57, D58). An MCP server is later. Which questions it answers.
- **The forms after v0.** An MCP server, an editor extension, and a mode of
  `open` that refreshes the page when the code changes. Named as later on
  [ticket 11](/wayfinder/tickets/11-what-form-does-the-tool-take.md).
- **Sharing after v0.** The private link for a company team: accounts,
  teams, a database and the sign-in method (D90). A link that shows the
  current state of a branch. Comments and live work together (D23). Named
  as later on
  [ticket 15](/wayfinder/tickets/15-how-is-a-view-shared-with-a-team.md).
- **How ikarita keeps improving.** The owner wants a framework that gets
  better over time (D20). The skill is inside the binary (D60), so one new
  version of the tool improves both. What the loop is that finds the
  improvements.
- **The parts after v0.** A first list is on
  [ticket 06](/wayfinder/tickets/06-what-is-a-part-on-the-map.md). The cut
  for v0 and the shape of the spec are decided (D105–D110).
- **The flow view after v0.** One request drawn as numbered steps through
  the parts (D29). Which facts it needs, and whether they come from the
  costly extraction layer, from a language model, or from both.
- **Groups.** A group is a set of parts with a name that is not in the
  code (D37). Not in v0. Who chooses the names, and how a group is drawn.
- **The path to the readers after v0.** What the v0 design must keep open so
  that people who do not code daily can be served later (D21). Doc comments
  are written for developers (D52); simpler text needs a second source of
  the description, from a language model.

## Out of scope

- **Building ikarita.** This map ends at the spec.
- **Views across several repositories.** One repository first (D11).
- **Detail at the function level.** Module and crate level first (D9).
- **Languages other than Rust, Go, TypeScript and JavaScript.** Rails, Python
  and others come later (D17). TypeScript and JavaScript come in
  `0.1.0-alpha.5` (D204, D213).
- **Export to other tools.** A model for LikeC4, Structurizr or another
  viewer is later than v0 (D27).
- **The regular vibe coder as a reader.** Later than the readers after v0 (D21).
- **The owner's agent-to-agent product direction.** Context only.
