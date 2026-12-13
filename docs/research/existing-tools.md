---
type: Research
title: "Existing tools against the four questions"
description: "No existing tool answers all four questions for Rust and Go with zero setup; architecture-as-code tools need hand-written models, AI wikis drift and have no impact view, and agent code graphs have impact and freshness but no architecture-level map in the repo."
x-ikarita-status: verified
tags: [archiframe, research, prior-art]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-11T15:46:05+09:00" }
---

# Existing tools against the four questions

The four questions:

- **Q1 Now**: what is the architecture now (always true)?
- **Q2 Role**: what does each part do?
- **Q3 Changed**: what changed since the developer last looked?
- **Q4 Impact**: if a part changes, which parts depend on it?

Research date: 2026-12-11. Repository facts (licence, last push, last release)
come from the GitHub API on that date, unless a source says otherwise. A claim
that I could not check in a primary source is marked "not verified".

## Findings in brief

- **The tools fall into five families.** (a) Architecture-as-code: Structurizr,
  LikeC4, IcePanel, Backstage. (b) AI wiki or AI diagram generators: DeepWiki,
  deepwiki-open, Google Code Wiki, GitDiagram, CodeViz, OpenWiki, Devin
  Codemaps. (c) Change-scoped (pull request) tools: PR Lens, CodeRabbit.
  (d) Code-graph tools for coding agents: CodeGraph, GitNexus,
  codebase-memory-mcp, code-review-graph, Understand-Anything. (e) Classic
  static dependency tools: dependency-cruiser, madge, go-callvis, goda,
  cargo-modules, Sourcetrail, ArchUnit, go-arch-lint.
- **Family (a) needs a hand-written model.** Structurizr, LikeC4, IcePanel and
  Backstage do not find structure in Rust or Go code. The only automatic
  discovery (Structurizr component finder) reads Java only [1][4][6][8][38][44].
  So the model drifts unless a person updates it.
- **Family (b) finds structure with an LLM, but freshness is weak.** Most
  regenerate on demand [11][15][16][18]. Google Code Wiki says it regenerates
  after each change, but only for public repositories [52]. OpenWiki keeps a
  markdown wiki fresh with a scheduled CI job [51]. None of family (b) shows
  dependents (Q4) as a first-class view.
- **Family (c) answers Q3 well, but only per pull request.** PR Lens draws
  the changed part of the architecture with new, changed and removed colours,
  and updates on every push [22]. It does not keep a standing map of the whole
  repository. It does not track "since I last looked" across many agent runs.
- **Family (d) answers Q4 and stays fresh by itself.** These tools parse Rust
  and Go with Tree-sitter, keep a graph current with file watchers or git
  hooks, and give callers, dependents and "impact of my diff" [46][47][48][49][50].
  But they target agents (MCP). They work at symbol level. Their architecture
  grouping is absent or LLM-assigned. Their output is a local dashboard or
  database, not markdown diagrams in the repo.
- **Family (e) is deterministic and current on demand, but narrow.** Each
  tool covers one language. dependency-cruiser has the best change model
  (`--affected` since a git revision) [32], but it is JavaScript and
  TypeScript only [31]. For Go, goda gives reverse reachability [57] and
  go-callvis gives call graphs [34]. For Rust, cargo-modules gives the module
  tree and internal dependencies of one crate [55]. None of them describe what
  a part does.
- **CodeSee no longer exists as a product.** GitKraken bought it in May 2024
  [24]. The codesee.io domain did not resolve on 2026-12-11 (DNS lookup).
  GitKraken "Codemaps" is still "in development" with early access only [25].
- **Sourcetrail lives on in forks, but without Rust or Go.** The original is
  archived since 2021 [27]. The active fork (petermost) supports C, C++ and
  Java and removed Python [28]. A one-person SCIP plugin adds Rust, with 0
  stars [30].
- **Structurizr moved to one monorepo.** The old `cli`, `lite` and `java`
  repositories were archived in 2026. Work continues in
  `structurizr/structurizr` (Apache-2.0, release v2026.10.26), which now has
  an MCP command [1][2][5].
- **The gap for archiframe:** no tool combines automatic and deterministic
  discovery for Rust and Go, a stable architecture-level map, a per-developer
  "since you last looked" view, a dependents view, and both markdown in the
  repo and an interactive view, kept fresh without a person or an agent
  remembering to do it.

## Family (a): architecture as code

### Structurizr

- **Maintained and licence.** Active. The monorepo `structurizr/structurizr`
  is Apache-2.0. Last push 2026-12-10. Last release v2026.10.26 [1]. The old
  `structurizr/cli` (last release v2025.11.09), `structurizr/lite` (MIT) and
  `structurizr/java` repositories are archived [2]. All commands are free,
  except "server", which needs a licence when you use the prebuilt binaries [3].
- **Rust and Go.** No automatic support. The component finder is listed only
  under "Java" [3]. Its code depends on BCEL and JavaParser, which read Java
  bytecode and Java source [4]. For Rust and Go you write the model by hand.
- **Manual description.** Yes. You write Structurizr DSL, a "models as code"
  language for the C4 model [1].
- **Staying current.** Nothing automatic for Rust or Go. You must edit the DSL.
  An `inspect` command checks the model, and a new `mcp` command lets an agent
  read and write the model [5]. Both still depend on someone updating it.
- **Changed and impact.** No diff between two points in the code was found in
  the docs. Impact follows only the relationships that a person wrote. Not
  verified that a dedicated dependents view exists.
- **Output.** Interactive diagrams (local, server, playground), and export to
  PlantUML, C4-PlantUML, Mermaid, WebSequenceDiagrams, a static site, PNG and
  SVG [3].

### LikeC4

- **Maintained and licence.** Active. MIT. Last push 2026-12-11. Last release
  v1.61.1 (2026-11-23) [6]. A hosted "LikeC4 Cloud" exists for `publish`; its
  price is not stated on the CLI page (not verified) [8].
- **Rust and Go.** Not applicable. LikeC4 reads only its own DSL. The CLI has
  no command that builds a model from source code [8].
- **Manual description.** Yes. "Define your architecture using a simple,
  expressive DSL" [7]. The README says diagrams are "generated from your code",
  but "code" here means the LikeC4 DSL files [6][8].
- **Staying current.** Diagrams rebuild when the DSL changes. A GitHub Action
  repository exists for CI work such as PNG export (MIT, pushed 2026-12-05)
  [10]. Nothing detects drift between the DSL and the real code.
- **Changed.** A LikeC4 "diff" is a named, proposed change set (like an RFC).
  It shows "As-is", "Changes" and "To-be". It is not a comparison between git
  commits [9]. `publish` stores one snapshot per commit in LikeC4 Cloud [8].
- **Impact.** Only along the hand-written relationships. Not verified as a
  dedicated feature.
- **Output.** Interactive static site, React and Web Components, MCP server,
  and export to PNG, JPEG, JSON, Markdown, Draw.io, Mermaid, DOT, D2 and
  PlantUML [7][8].

### IcePanel

- **Maintained and licence.** Active SaaS. Proprietary (no open-source
  licence found). Free tier: 1 editor, up to 100 model objects. Paid: Growth
  $40 and Scale $80 per editor per month (annual), plus Enterprise [37].
- **Rust and Go.** Not applicable. IcePanel does not read code.
- **Manual description.** Yes. You build the model in the app or import a
  YAML or JSON file. The docs say you can "generate this file from a data
  source, script or using an LLM" [38]. AI features only write descriptions
  and summaries for objects you already have [40].
- **Staying current.** Nothing automatic from code. "Auto version" makes a
  weekly snapshot of the model, not of the code [39].
- **Changed.** Versions are static snapshots of the model, with revert on
  paid plans [39]. No compare or diff view is listed on the pricing page [37].
- **Impact.** A "Dependencies view" shows incoming and outgoing dependencies
  of an object, over the hand-made model [41].
- **Output.** Interactive hosted diagrams, flows, share links, API, MCP
  server [37][41].

### Backstage TechDocs (and the Software Catalog)

- **Maintained and licence.** Active. Apache-2.0. Last release v1.57.4
  (2026-11-27) [45].
- **Rust and Go.** Not applicable. TechDocs is hand-written markdown [42].
- **Manual description.** Yes. "Engineers write their documentation in
  Markdown files which live together with their code" [42]. In the catalog,
  `dependsOn`, `providesApis` and `consumesApis` are written by hand in
  `catalog-info.yaml` [44].
- **Staying current.** The recommended setup rebuilds the site in CI on each
  push (`techdocs-cli generate` and `publish`) [43]. This keeps the site in
  step with the markdown, not with the code.
- **Changed.** No. **Impact.** The catalog derives `dependencyOf` from
  hand-written `dependsOn` [44]. This is service level, not code level.
- **Output.** A static MkDocs site inside the Backstage portal [42][43].

## Family (b): AI wiki and AI diagram generators

### DeepWiki (Cognition)

- **Maintained and licence.** Active hosted service, closed source. Free for
  public GitHub repositories. For private repositories, low effort is free;
  medium and high effort cost ACUs [11].
- **Rust and Go.** The docs do not list languages (not verified). It is
  LLM-based, so it reads any text.
- **Manual description.** No. You can steer it with an optional
  `.devin/wiki.json` (`repo_notes`, `pages`) [11].
- **Staying current.** The docs do not describe automatic refresh on commits.
  The config guide says "Commit the file and regenerate your wiki" [11]. Not
  verified how often public wikis on deepwiki.com refresh.
- **Changed and impact.** Not described in the docs [11].
- **Output.** Hosted interactive wiki with architecture diagrams and source
  links [11]. A free, no-auth MCP server gives `read_wiki_structure`,
  `read_wiki_contents` and `ask_wiki_question` for public repositories [12].

### deepwiki-open (AsyncFuncAI)

- **Maintained and licence.** Active. MIT. Last commit 2026-11-26. No GitHub
  releases; it ships a Docker image and a Helm chart [13].
- **Rust and Go.** Language-neutral (LLM). Not verified on Rust or Go repos.
- **Manual description.** No. It analyses the repository, writes docs and
  draws diagrams [13].
- **Staying current.** Manual. The UI has a "Refresh Wiki" button, and the
  wiki is cached on the server [14].
- **Changed and impact.** No such feature was found [13][14].
- **Output.** Interactive web wiki with Mermaid diagrams. "Export as Markdown"
  and "Export as JSON" [14].

### GitDiagram

- **Maintained and licence.** Active. MIT. Last commit 2026-12-10 [15]. The
  hosted site is free; it shows an ad slot [15].
- **Rust and Go.** Language-neutral (LLM). A diagram is made "from the
  repository's file tree, its README and up to 12 source files" [16].
- **Manual description.** No.
- **Staying current.** No. The diagram "shows the repository as it was when it
  was made". You press Regenerate to redraw it [16].
- **Changed and impact.** No.
- **Output.** Interactive Mermaid diagram with click-to-code, PNG export,
  Mermaid source, a markdown version at `/owner/repo.md`, a remote MCP server,
  and narrated videos [15].

### CodeViz

- **Maintained and licence.** Commercial (YC S24). Closed source. The public
  GitHub repository is for issues only, with no licence; last push
  2025-12-08 [18]. Prices are not shown on the home page (not verified) [17].
- **Rust and Go.** "CodeViz uses LLMs to understand your code in any
  programming language" [18]. Not verified on Rust or Go.
- **Manual description.** No. It also runs local static analysis and
  embeddings [18].
- **Staying current.** The site says "CodeViz keeps your documentation in
  sync" but does not say how [17]. The extension has a manual "Regenerate
  Architecture" command [18].
- **Changed.** The site claims "Visualize code changes instantly" and diff
  layers, with versions stored in Git [17]. Details not verified.
- **Impact.** Not verified.
- **Output.** Interactive maps in VS Code, C4 and UML style, Mermaid export,
  Draw.io files [17][18].

### Google Code Wiki

- **Maintained and licence.** Google service, closed source, public preview
  since 2025-11-13 [52]. Current status on 2026-12-11 not verified (the site
  did not render text).
- **Rust and Go.** Not stated. LLM-based (Gemini).
- **Manual description.** No.
- **Staying current.** "Code Wiki scans the full codebase and regenerates the
  documentation after each change" [52]. The website "ingests public
  repositories". A Gemini CLI extension for private repos was "coming soon"
  [52]; not verified if it shipped.
- **Changed and impact.** Not described [52].
- **Output.** Hosted wiki with "always-current architecture, class, and
  sequence diagrams" and a chat [52].

### OpenWiki (LangChain)

- **Maintained and licence.** Active. MIT. Release v0.9.0 (2026-11-05) [51].
- **Rust and Go.** Language-neutral (LLM). Not verified on Rust or Go.
- **Manual description.** No.
- **Staying current.** Best in this family. It tracks "Claims" back to source
  evidence. An update checks which evidence changed since the last run, and a
  clean update skips model work. Example workflows run on a schedule in
  GitHub Actions, GitLab CI or Bitbucket and open a docs pull request [51].
- **Changed.** Indirectly: it updates pages whose evidence changed [51]. No
  user-facing "what changed" view was found.
- **Impact.** Not found.
- **Output.** A markdown wiki in the repository with Mermaid diagrams that are
  validated after each run, plus a local or static interactive node-graph
  viewer [51].

### Devin Codemaps (formerly Windsurf Codemaps)

- An agent builds "shareable hierarchical maps of your codebase" from a prompt,
  on demand. Maps are stored on Cognition servers and shared within a team.
  The docs do not say they update when code changes [53]. Closed source.

## Family (c): change-scoped tools

### PR Lens (`@coldtea/pr-lens-cli`, coldteadotai/pr-lens)

- **Maintained and licence.** Active. MIT. Last push 2026-12-03. GitHub release
  v0.15.0 (2026-11-07) [22]. The npm CLI is at 0.15.3 (2026-11-24) [23]. The
  hosted GitHub App is "free for open source"; private-repo pricing is not
  stated in the README (not verified) [22].
- **Rust and Go.** The CLI sends the diff to an LLM [22]. Not verified on Rust
  or Go repos.
- **Manual description.** No. An optional `.github/pr-lens.yml` lets you
  rename, exclude, pin and group parts. These fixes "keep working as the code
  changes" [22].
- **Staying current.** The App "updates that comment on every push". The
  Action, GitLab component and Bitbucket pipe run in CI on each pull request
  [22]. Outside a pull request, an agent skill or the CLI maps a change on
  demand [22].
- **Changed (Q3).** Yes, and this is its focus. It draws the parts a change
  touches, "set against the system around it". Green is new, amber is changed,
  red is removed [22]. The diff is between the merge base and the branch [22].
- **Impact (Q4).** Partly. It calls the view "architecture blast radius" and
  flags "what could break" (the review is only in the hosted app) [22]. The
  blast radius is LLM-inferred from the diff, not a computed dependents graph.
- **Output.** Animated light and dark SVGs in the pull request comment,
  markdown comment text, an interactive canvas with walkthroughs, and a JSON
  graph. `export` writes `.github/pr-lens.map.json`, "a stored map of the
  system, worth committing" [22].

### CodeRabbit (walkthrough diagrams)

- Closed-source SaaS code reviewer. For pull requests that change component
  interactions, it posts Mermaid sequence diagrams of the new flow in the
  walkthrough comment. On by default [54]. Per pull request only; no standing
  map. Rust and Go support not checked.

## Family (d): code graphs for coding agents

### CodeGraph (colbymchenry/codegraph)

- **Maintained and licence.** Active. MIT. Release v1.6.7 (2026-11-30) [47].
- **Rust and Go.** Yes. Go and Rust are in its language list, with benchmarks
  on Tokio (Rust) and Gin (Go) [47].
- **Manual description.** No. A Rust parsing kernel builds a graph of symbols,
  calls and dependencies [47].
- **Staying current.** Yes, without an agent. A native file watcher re-indexes
  changed files after a debounce. "The index is never stale" [47].
- **Changed.** Not as a user view (not found).
- **Impact.** Yes. "Trace callers, callees, and the full impact radius of any
  symbol" [47].
- **Output.** A local index used through MCP and a CLI. No architecture
  diagram or markdown was found [47].

### GitNexus

- **Maintained and licence.** Active. **PolyForm Noncommercial 1.0.0**, not
  open source in the OSI sense; commercial licence sold separately. Release
  v1.6.12 (2026-09-12) [48].
- **Rust and Go.** Yes, both have registered providers [48].
- **Manual description.** No (Tree-sitter, no LLM for indexing) [48].
- **Staying current.** `analyze` registers Claude Code hooks, and
  `analyze --watch` re-indexes on file change [48].
- **Changed.** `detect_changes` reviews the impact of a git diff [48].
- **Impact.** Yes. `impact <symbol> --direction upstream`, plus `context` for
  callers [48].
- **Output.** MCP tools, CLI, a web UI graph view, and optional generated wiki
  [48].

### codebase-memory-mcp

- **Maintained and licence.** Active. MIT. Release v0.13.0 (2026-12-09) [49].
- **Rust and Go.** Yes. Type resolution via "Hybrid LSP" covers Go and Rust
  [49].
- **Manual description.** No.
- **Staying current.** Active MCP sessions keep indexes in sync; watched
  projects re-index; hooks add context to agents [49].
- **Changed.** `detect_changes` maps uncommitted changes to affected symbols;
  `compare_graphs` compares indexed snapshots [49].
- **Impact.** Yes. "File impact shows what depends on the open file", with
  callers and related tests [49].
- **Output.** MCP tools, a local web UI ("CBM Lens"), and an optional
  compressed graph snapshot `.codebase-memory/graph.db.zst` to commit [49].

### code-review-graph

- **Maintained and licence.** Active. MIT. Release v2.4.0 (2026-11-11) [50].
- **Rust and Go.** Yes (listed) [50].
- **Manual description.** No (Tree-sitter into SQLite) [50].
- **Staying current.** Editor hooks, git hooks (pre-commit, post-checkout,
  post-merge, post-rewrite) and watch mode re-parse only changed files [50].
- **Changed and impact.** Yes. "Shows what a change can break. The callers,
  dependents and tests it can reach, with a risk score" [50].
- **Output.** MCP and CLI. No architecture diagram output found [50].

### Understand-Anything

- **Maintained and licence.** Active. MIT. Release v2.9.8 (2026-11-15) [46].
- **Rust and Go.** Yes. The core has `go.ts` and `rust.ts` language configs;
  the README shows a committed graph for a Go repo [46].
- **Manual description.** No. Tree-sitter extracts structure. An LLM adds
  plain-English summaries, architecture layers, business domains and tours
  [46]. This answers Q2, but the text is model-written.
- **Staying current.** `/understand --auto-update` installs a post-commit
  hook that patches the graph on each commit. Re-runs are incremental [46].
  The first run "can consume a significant number of tokens" [46].
- **Changed and impact.** `/understand-diff` shows "which parts of the system
  your changes affect before you commit" [46].
- **Output.** A graph committed in `.ua/` and an interactive local dashboard
  coloured by layer [46]. No markdown diagrams found.

## Family (e): classic static tools

### dependency-cruiser

- **Maintained and licence.** Active. MIT. Release v18.9.1 (2026-12-08) [31].
- **Rust and Go.** No. JavaScript, TypeScript and CoffeeScript only [31].
- **Manual description.** No for structure; optional rules in a config [31].
- **Staying current.** Re-run on demand or in CI [32].
- **Changed.** Yes. `--affected` shows "modules and their transitive
  dependents since a git revision" [32].
- **Impact.** Yes. `--reaches` shows transitive dependents [32].
- **Output.** DOT, folder-level `ddot`, `archi`, an interactive dot webpage,
  Mermaid, D2, markdown, HTML, JSON and CI formats [32]. This is the closest
  model for archiframe's Q3 and Q4, but for the wrong languages.

### madge

- **Maintained and licence.** MIT. Last commit 2026-01-21, last npm release
  8.0.0 on 2024-08-05 [33]. Low activity.
- **Rust and Go.** No. CommonJS, AMD and ES modules [33].
- **Manual description.** No. **Staying current.** On demand.
- **Changed.** No. **Impact.** `.depends()` lists modules that depend on a
  given module [33].
- **Output.** Graphviz images, DOT, JSON, circular-dependency lists [33].

### go-callvis

- **Maintained and licence.** MIT. Last release v0.7.1 (2025-01-02); last push
  2026-03-30 [34]. Low activity.
- **Rust and Go.** Go only [34].
- **Manual description.** No. It runs pointer analysis to build the call
  graph [34].
- **Staying current.** On demand. **Changed.** No. **Impact.** Not directly;
  you can focus one package and see its calls [34].
- **Output.** An interactive local web viewer of SVGs per package, or a static
  SVG or PNG file [34].

### Other Go tools

- **goda** (MIT, v0.10.2, 2026-10-13): package graphs and `reach(...)`
  queries, which give reverse reachability (impact) for Go packages. Output is
  DOT for Graphviz [57].
- **godepgraph** (MIT, last push 2025-06-24): package dependency graph as DOT
  [58].
- **go-arch-lint** (MIT, v1.19.3, 2026-11-28) and **arch-go** (MIT, v2.1.2,
  2026-02-03): you write the intended architecture in YAML; the tool compares
  it with real imports in CI. go-arch-lint can draw the graph [59][60].

### Rust tools

- **cargo-modules** (MPL-2.0, v0.28.0 on crates.io 2026-10-18, pushed
  2026-12-01): `structure` prints a crate's module tree; `dependencies` prints
  internal dependencies as DOT; `orphans` finds unlinked files [55]. One crate
  at a time. No change or impact view.
- **cargo-depgraph**: crate-level dependency graph as DOT. The repository is
  archived [56].

### Sourcetrail and its forks

- **Original** (CoatiSoftware): GPL-3.0, archived, last release 2021.4.19
  [27].
- **petermost/Sourcetrail**: active (release 2026.10, pushed 2026-12-10),
  GPL-3.0, "Supporting C/C++ and Java"; Python support was removed. Binary
  releases are for sponsors [28].
- **OpenSourceSourceTrail/Sourcetrail**: archived after release 3.0.0
  (2026-09-05) [29].
- **Rust**: a one-person SCIP plugin (rust-analyzer via SCIP) exists for
  another fork, 0 stars [30]. **Go**: none found.
- **What it does.** An interactive desktop explorer of symbols, references and
  call graphs, built from a full index. No change view. You can see who
  references a symbol, which is a form of impact [28]. Re-index on demand.

### ArchUnit and ts-arch

- **ArchUnit**: Apache-2.0, v1.5.1 (2026-09-25). Java bytecode only. You write
  architecture rules as unit tests; CI fails when code breaks them [35].
- **ts-arch**: MIT, v5.4.1 (2024-12-23). TypeScript and JavaScript only. It
  can check that code "adheres to" a PlantUML diagram file [36].
- Neither covers Rust or Go. They test rules; they draw nothing. The Go
  equivalents are go-arch-lint and arch-go [59][60].

### CodeSee

- **Status.** Gone as a standalone product. GitKraken acquired CodeSee on
  2024-05-14 [24]. The codesee.io domain did not resolve on 2026-12-11 (DNS
  lookup by the author). GitKraken's "Codemaps" page says "currently in
  development and will be available through early access" [25].
- **Go.** CodeSee had a Go helper (`codesee-deps-go`, last release 2021) [26].
- Nothing is usable today.

### Swimm

- **Maintained and licence.** Commercial, closed source. The company now sells
  "agentic modernization" with focus on COBOL, JCL, PL/I, Java and .NET [19].
  No prices on the site [19].
- **Rust and Go.** The docs do not list languages (not verified) [21].
- **Manual description.** Docs are written by people (with AI help). Swimm
  then tracks code snippets inside the docs [20].
- **Staying current.** Auto-sync runs in CI. It updates snippets after routine
  changes. For larger changes a verification check fails and flags the doc
  [20]. The new platform claims a map "in sync with every commit" [19].
- **Changed and impact.** Snippet drift only. No architecture diff or
  dependents view found [19][20].
- **Output.** Docs in the IDE and on the platform [21].

## Comparison table

Legend: **Yes** = built in. **Part** = partial or LLM-inferred. **No** = not
found. **NV** = not verified. "Setup" = hand-written model or rules needed.

| Tool | Q1 Now (fresh) | Q2 Role | Q3 Changed | Q4 Impact | Rust | Go | Setup | Licence |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Structurizr | No (hand edits) | Yes (hand) | No | Part (hand edges) | No | No | DSL | Apache-2.0 (server licence for binaries) |
| LikeC4 | No (hand edits) | Yes (hand) | Part (proposed diffs) | Part (hand edges) | No | No | DSL | MIT |
| IcePanel | No | Yes (hand, AI text) | Part (snapshots) | Yes (hand model) | No | No | Manual model | Proprietary SaaS |
| Backstage TechDocs | No | Yes (hand) | No | Part (service level) | No | No | Markdown + YAML | Apache-2.0 |
| DeepWiki | Part (regenerate) | Yes (LLM) | No | No | NV | NV | None | Closed, free for public |
| deepwiki-open | Part (refresh button) | Yes (LLM) | No | No | NV | NV | None | MIT |
| Google Code Wiki | Yes, public repos | Yes (LLM) | No | No | NV | NV | None | Closed, preview |
| GitDiagram | No (regenerate) | Part (LLM) | No | No | Part | Part | None | MIT |
| CodeViz | Part (claimed) | Yes (LLM) | Part (claimed) | NV | NV | NV | None | Closed, paid tiers |
| OpenWiki | Yes (scheduled CI) | Yes (LLM) | Part (internal) | No | NV | NV | None | MIT |
| PR Lens | Per PR only | Part | Yes (per PR) | Part (LLM) | NV | NV | Optional YAML | MIT |
| CodeRabbit | Per PR only | Part | Yes (per PR) | No | NV | NV | None | Closed SaaS |
| CodeGraph | Yes (watcher) | No | No | Yes | Yes | Yes | None | MIT |
| GitNexus | Yes (watch, hooks) | Part | Yes (git diff) | Yes | Yes | Yes | None | PolyForm Noncommercial |
| codebase-memory-mcp | Yes (sync) | Part | Yes (snapshots) | Yes | Yes | Yes | None | MIT |
| code-review-graph | Yes (hooks) | No | Yes | Yes | Yes | Yes | None | MIT |
| Understand-Anything | Yes (post-commit hook) | Yes (LLM) | Yes (diff) | Yes | Yes | Yes | None | MIT |
| dependency-cruiser | On demand / CI | No | Yes (`--affected`) | Yes (`--reaches`) | No | No | Optional rules | MIT |
| madge | On demand | No | No | Part | No | No | None | MIT |
| go-callvis | On demand | No | No | Part | No | Yes | None | MIT |
| goda | On demand | No | No | Yes (`reach`) | No | Yes | None | MIT |
| cargo-modules | On demand | No | No | No | Yes (one crate) | No | None | MPL-2.0 |
| Sourcetrail (forks) | On demand | No | No | Part (references) | No (NV plugin) | No | None | GPL-3.0 |
| ArchUnit / ts-arch | CI test | No | No | No | No | No | Rules in code | Apache-2.0 / MIT |
| go-arch-lint / arch-go | CI test | No | No | No | No | Yes | YAML rules | MIT |
| CodeSee | Dead | — | — | — | — | — | — | — |
| Swimm | Part (snippet sync) | Yes (hand) | No | No | NV | NV | Hand docs | Closed |

## Gaps no tool covers

1. **"Since you last looked" (Q3 as asked).** Tools diff against a git
   revision, a pull request base, or the last generation run
   [22][32][46][48][49][51]. No tool stores a per-developer "last seen" marker
   and shows the cumulative change in architecture across many agent commits
   and branches since then.
2. **Deterministic architecture level for Rust and Go.** Agent code graphs
   parse Rust and Go well, but at symbol level [47][48][49][50]. Grouping into
   architecture parts is either absent or done by an LLM [46]. No tool maps a
   Cargo workspace or Go module into stable, named parts with stable ids over
   time without a hand-written model.
3. **Fresh without a person or an agent remembering.** Architecture-as-code
   drifts by design [1][6][37]. AI wikis mostly regenerate on demand
   [11][14][16]. The fresh tools rely on a local watcher or hooks that each
   developer must install [46][47][50], or on a CI job that someone must add
   [43][51]. No tool combines a committed, CI-checked map (fails when stale)
   with local freshness.
4. **Impact at the architecture level, shown as a diagram.** Computed
   dependents exist only at symbol or module level (agent graphs, goda,
   dependency-cruiser) [32][47][57]. Hand-made tools show dependents only of
   hand-drawn edges [41]. PR Lens shows an LLM-inferred "blast radius" per
   pull request [22]. No tool draws "if this part changes, these parts are
   affected" from real code at the architecture level for Rust or Go.
5. **Both outputs from one source.** No tool for Rust and Go gives markdown
   with diagrams committed in the repo and an interactive view from the same
   computed model. LikeC4 and Structurizr do both, but from a hand-written
   model [3][8]. OpenWiki writes markdown and a viewer, but the content is
   LLM prose [51]. Agent graphs give an interactive view but no markdown
   diagrams [46][49].
6. **Trustworthy "what each part does" (Q2).** Answers are either hand-written
   (drifts) or LLM-written (can be wrong, costs tokens, changes between runs)
   [11][16][46]. Only OpenWiki ties claims to source evidence and re-checks
   them [51]. No tool does this for a code-derived architecture map.

## Sources

1. structurizr/structurizr repository (README, Apache-2.0 LICENSE, releases) — https://github.com/structurizr/structurizr
2. structurizr/cli repository (archived; also structurizr/lite and structurizr/java archived) — https://github.com/structurizr/cli
3. Structurizr documentation home (editions, licensing, export formats, component finder under Java) — https://docs.structurizr.com/
4. Structurizr component finder module and pom.xml (BCEL, JavaParser) — https://github.com/structurizr/structurizr/tree/main/structurizr-component
5. Structurizr application changelog (mcp command, inspect) — https://github.com/structurizr/structurizr/blob/main/changelog-application.md
6. likec4/likec4 repository (README, MIT, releases) — https://github.com/likec4/likec4
7. LikeC4 home page — https://likec4.dev/
8. LikeC4 CLI documentation — https://likec4.dev/tooling/cli/
9. LikeC4 model diff documentation — https://likec4.dev/dsl/diff/
10. likec4/actions repository — https://github.com/likec4/actions
11. Devin docs, DeepWiki — https://docs.devin.ai/work-with-devin/deepwiki
12. Devin docs, DeepWiki MCP — https://docs.devin.ai/work-with-devin/deepwiki-mcp
13. AsyncFuncAI/deepwiki-open repository (README, MIT) — https://github.com/AsyncFuncAI/deepwiki-open
14. deepwiki-open UI strings and wiki router — https://github.com/AsyncFuncAI/deepwiki-open/blob/main/src/messages/en.json and https://github.com/AsyncFuncAI/deepwiki-open/blob/main/api/routers/wiki.py
15. ahmedkhaleel2004/gitdiagram repository (README, MIT) — https://github.com/ahmedkhaleel2004/gitdiagram
16. GitDiagram support page source — https://github.com/ahmedkhaleel2004/gitdiagram/blob/main/src/app/support/page.tsx
17. CodeViz home page — https://www.codeviz.ai/
18. CodeViz public issue repository (README) — https://github.com/EdisonLabs-Inc/CodeViz-Public
19. Swimm home page — https://swimm.io/
20. Swimm docs, Auto-sync — https://docs.swimm.io/features/keep-docs-updated-with-auto-sync/
21. Swimm docs home and FAQ — https://docs.swimm.io/ and https://docs.swimm.io/faq/
22. coldteadotai/pr-lens repository (README, MIT, releases) — https://github.com/coldteadotai/pr-lens
23. npm package @coldtea/pr-lens-cli — https://www.npmjs.com/package/@coldtea/pr-lens-cli
24. GitKraken blog, acquisition of CodeSee (2024-05-14) — https://www.gitkraken.com/blog/gitkraken-launches-devex-platform-acquires-codesee
25. GitKraken Codemaps page — https://gitkraken.com/solutions/codemaps
26. Codesee-io/codesee-deps-go repository — https://github.com/Codesee-io/codesee-deps-go
27. CoatiSoftware/Sourcetrail repository (archived) — https://github.com/CoatiSoftware/Sourcetrail
28. petermost/Sourcetrail repository (README, releases) — https://github.com/petermost/Sourcetrail
29. OpenSourceSourceTrail/Sourcetrail repository (archived) — https://github.com/OpenSourceSourceTrail/Sourcetrail
30. 5hif7y/sourcetrail-plugin-scip repository — https://github.com/5hif7y/sourcetrail-plugin-scip
31. sverweij/dependency-cruiser repository — https://github.com/sverweij/dependency-cruiser
32. dependency-cruiser CLI documentation — https://github.com/sverweij/dependency-cruiser/blob/main/doc/cli.md
33. pahen/madge repository and npm package — https://github.com/pahen/madge and https://www.npmjs.com/package/madge
34. ondrajz/go-callvis repository (README, releases) — https://github.com/ondrajz/go-callvis
35. TNG/ArchUnit repository — https://github.com/TNG/ArchUnit
36. ts-arch/ts-arch repository — https://github.com/ts-arch/ts-arch
37. IcePanel pricing — https://icepanel.io/pricing
38. IcePanel docs, Model Imports — https://docs.icepanel.io/core-features/model-imports
39. IcePanel docs, Versioning — https://docs.icepanel.io/future-state-design/versioning
40. IcePanel docs, AI in IcePanel — https://docs.icepanel.io/other-information/ai-in-icepanel
41. IcePanel docs home (Dependencies view, Flows) — https://docs.icepanel.io/
42. Backstage TechDocs overview — https://backstage.io/docs/features/techdocs/
43. Backstage TechDocs CI/CD — https://backstage.io/docs/features/techdocs/configuring-ci-cd
44. Backstage catalog descriptor format — https://backstage.io/docs/features/software-catalog/descriptor-format
45. backstage/backstage repository — https://github.com/backstage/backstage
46. Lum1104/Understand-Anything repository (README, language configs) — https://github.com/Lum1104/Understand-Anything
47. colbymchenry/codegraph repository — https://github.com/colbymchenry/codegraph
48. abhigyanpatwari/GitNexus repository (README, LICENSE) — https://github.com/abhigyanpatwari/GitNexus
49. DeusData/codebase-memory-mcp repository — https://github.com/DeusData/codebase-memory-mcp
50. tirth8205/code-review-graph repository — https://github.com/tirth8205/code-review-graph
51. langchain-ai/openwiki repository — https://github.com/langchain-ai/openwiki
52. Google Developers Blog, "Introducing Code Wiki" (2025-11-13) — https://developers.googleblog.com/introducing-code-wiki-accelerating-your-code-understanding/
53. Devin docs, Codemaps — https://docs.devin.ai/desktop/codemaps
54. CodeRabbit docs, Walkthroughs — https://docs.coderabbit.ai/pr-reviews/walkthroughs
55. regexident/cargo-modules repository and crates.io entry — https://github.com/regexident/cargo-modules and https://crates.io/crates/cargo-modules
56. jplatte/cargo-depgraph repository (archived) — https://github.com/jplatte/cargo-depgraph
57. loov/goda repository — https://github.com/loov/goda
58. kisielk/godepgraph repository — https://github.com/kisielk/godepgraph
59. fe3dback/go-arch-lint repository — https://github.com/fe3dback/go-arch-lint
60. arch-go/arch-go repository — https://github.com/arch-go/arch-go
