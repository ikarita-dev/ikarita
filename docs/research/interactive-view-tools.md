---
type: Research
title: "Tools that can draw an interactive architecture view"
description: "Only Mermaid renders inside GitHub markdown, and GitHub runs no script in any SVG, so the markdown view is static. A hand-written SVG and vanilla-JS view, Cytoscape.js or Graphviz-in-WASM can each give an interactive view as one offline HTML file. Native Go and Rust ports of ELK and dagre now allow layout without Node.js."
x-ikarita-status: verified
tags: [archiframe, research, visualization]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-11T15:49:10+09:00" }
---

# Tools that can draw an interactive architecture view

This note answers ticket
[04 — Which tools can draw an interactive architecture view?](/wayfinder/tickets/04-which-tools-can-draw-an-interactive-architecture-view.md).
All facts come from primary sources: official docs, project repositories,
licence files, package registries and GitHub's own docs. They were read on
2026-12-11. A number in square brackets points to the "Sources" list. When
a claim could not be checked, the text says "not verified". This note does
not pick a tool. The owner decides.

Words used here:

- **Changed** means a part that changed since the reader last looked.
- **Impact** means the parts that depend on a part (its dependents).
- **Levels** means repository → crate or package → module.

## Findings in brief

1. **Only Mermaid draws inside GitHub markdown.** GitHub renders four
   diagram syntaxes in markdown: Mermaid, GeoJSON, TopoJSON and ASCII STL
   [6]. Every other tool must reach GitHub as an image file.
2. **GitHub runs no script in an SVG.** GitHub says SVGs "don't currently
   support inline scripting or animation" [7]. Raw files come with
   `Content-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; sandbox`
   (checked with `curl` on 2026-12-11) [10]. An SVG shown with `<img>` also
   runs no JavaScript in a browser [11]. GitHub also sanitizes rendered
   markdown and removes `script` tags [9]. So hover, click-to-highlight and
   zoom are not possible on GitHub. A static "changed" colour and static
   "impact" colours are possible.
3. **Animation on GitHub is disputed.** GitHub's docs say SVG animation is
   not supported [7]. PR Lens says its SMIL animation does play inside a
   real pull request comment when the SVG is loaded as `<img>` [3]. Not
   verified by this research.
4. **Markdown can still give some structure.** GitHub supports `<details>`
   (collapsed sections) [63] and `<picture>` (light and dark images) [64].
   Relative links can join one page per level [64]. A markdown view can
   "zoom" by page links, not by a live zoom.
5. **Mermaid flowchart is the strongest markdown option.** It has
   `classDef` styling for "changed" and "impact" [12]. Since v12 it uses
   ELK layout by default, bundled in Mermaid [12]. It can collapse a
   subgraph, but only in the source, not by a click [12]. Mermaid C4 does
   not lay out automatically [13]. The `architecture-beta` type has no
   documented colour styling and is still beta [14].
6. **For an interactive view as one offline file, the realistic options
   are:** a hand-written SVG with vanilla JavaScript; Cytoscape.js (one
   script, no dependencies) [48]; Graphviz SVG with Viz.js, whose WASM is
   inlined in one JavaScript file [41]; or Mermaid in the page [12][15].
   LikeC4 can also build one self-contained HTML file, but it uses React
   and Node.js [25][28].
7. **Layout no longer needs Node.js.** D2 now runs ELK and dagre as native
   Go ports (`elk-go`, `dagro`) [23][24]. Rust has young ports of ELK
   (`elk-layout`), dagre (`dugong`, `dagre`), fCoSE (`manatee`) and
   Graphviz (`graphviz-pure-layout`), plus a headless Mermaid renderer
   (`merman`) [16][58]. Go has `go-graphviz`, with Graphviz as embedded
   WASM [60]. Most of these ports are less than two months old [58].
8. **PR Lens is a library, but a narrow one.** It is MIT [1]. Its schema
   and renderer are npm packages with a documented API [2][3]. The renderer
   writes static, script-free, animated SVG for GitHub. It caps a document
   at 256 nodes, 512 edges and 16 lanes [2]. Its interactive canvas is a
   hosted service. The canvas code is not in the public repository [1][4].
9. **React Flow, Svelte Flow, LikeC4's viewer, Excalidraw and tldraw need
   a framework.** They do not fit plain HTML and vanilla JS [28][51][54][55].
   tldraw needs a licence key in production [55].
10. **D2's best layout engine, TALA, is closed source and paid.** Its
    repository is archived [19]. D2 itself (MPL-2.0) and its dagre and ELK
    engines are open [17][23].

## Options

### Mermaid — flowchart

- **Changed and impact.** Static: yes. `classDef` and `class` colour nodes;
  `linkStyle` colours edges by their order number [12]. Hover or click
  highlight: not built in. Click callbacks work only with
  `securityLevel: 'loose'`; the default `strict` turns clicks off [12].
  In your own HTML page you can add JavaScript on the SVG output.
- **Click, collapse, zoom.** Click links or callbacks: yes, with `loose`
  [12]. Collapse: a subgraph can be drawn as one node with
  `@{ view: collapsed }` (v11.17.0+). This is set in the source; the docs
  name no click toggle [12]. Zoom between levels: not built in. One
  diagram per level, joined by links, is the usual way.
- **Layout.** Since v12.0.0, flowcharts use ELK by default, bundled with
  Mermaid. Dagre is still available [12]. A subgraph's direction is
  ignored when its nodes link outside it [12]. Quality for 20–200 nodes was
  not measured here.
- **GitHub.** Yes. Mermaid renders in markdown files, issues, pull
  requests, discussions and wikis [6], and in `.mmd` and `.mermaid` files
  [7]. GitHub renders it in an iframe served by its "Viewscreen" service
  [8]. Which `securityLevel` GitHub uses, and whether `click` works there:
  not verified. GitHub's docs do not describe click events [6].
- **One offline file.** Yes. `mermaid.min.js` 12.4.1 is one file of about
  5.8 MB [15]. It can be inlined into an HTML file.
- **Without Node.js.** Yes, for markdown: the tool writes only text. To
  pre-render SVG, the official path is JavaScript. The Rust crate `merman`
  renders Mermaid 12.4.1 syntax headless, "no browser or JavaScript
  runtime" (Apache-2.0 or MIT; EPL-2.0 for its ELK part) [16].
- **Plain HTML and vanilla JS.** Yes. One script tag.
- **Licence and maintenance.** MIT. 12.4.1 released 2026-12-01 [15][61].

### Mermaid — C4

- **Changed and impact.** Static styling is limited. `UpdateElementStyle`
  changes defaults. Custom tags (`AddElementTag`) are "not yet supported"
  [13].
- **Click, collapse, zoom.** `$link` is not supported yet [13].
- **Layout.** Weak for generated graphs. "The layout does not use a fully
  automated layout algorithm." Position depends on statement order [13].
- **GitHub.** GitHub renders Mermaid [6]. C4 rendering on GitHub
  specifically: not verified.
- **Other facts.** As for Mermaid flowchart.

### Mermaid — `architecture` (architecture-beta)

- **Changed and impact.** The docs cover icons only. They describe no node
  colour styling [14]. Not verified whether `classDef`-style styling works.
- **Click, collapse, zoom.** The docs mention no click handlers [14].
- **Layout.** Uses fcose (from Cytoscape.js) [14]. Groups can nest with
  `in` [14]. Known limits: siblings can overlap (issue #6120); declared
  order must not contradict edge directions, or the layout "will fail to
  render"; edges are tied to sides (T, B, L, R) [14]. The syntax may still
  change in a backwards-incompatible way [14].
- **GitHub.** Depends on GitHub's Mermaid version. Not verified. GitHub
  shows its version with an `info` block [6].
- **Other facts.** As for Mermaid flowchart. Introduced in v11.1.0 [14].

### D2

- **Changed and impact.** Static: yes, with styles on shapes and
  connections (styling is part of the language; not checked in detail).
  Hover: tooltips only, as SVG `<title>` text [20]. No built-in "highlight
  dependents" behaviour.
- **Click, collapse, zoom.** Links open a URL on click [20]. Levels: D2
  "boards" (`layers`, `scenarios`, `steps`) give several diagrams in one
  file [21]. The docs on board export are incomplete [21]. No collapse
  feature was found.
- **Layout.** Three engines [18]:
  - **dagre** (default): fast, layered. Connections from a container to
    its own child do not work [18].
  - **ELK**: "more mature than dagre". Supports `width` and `height` on
    containers [18].
  - **TALA**: designed for software architecture. Only TALA supports
    per-container `direction` and position locking [18].
- **Licences.** D2 is MPL-2.0 [17]. Its ELK engine is now `elk-go`, a
  native Go port of ELK (EPL-2.0) [23][24]. Its dagre engine is `dagro`, a
  native Go port (MIT) "with no JavaScript runtime" [24]. TALA is
  closed source, needs a paid licence for commercial use, and adds a
  watermark without one [19]. The TALA repository is archived; its last
  release is v0.4.3 of 2025-08-19 [19][61].
- **GitHub.** No native render. A D2 SVG can be committed and shown as an
  image. Scripts do not run [7][10].
- **One offline file.** SVG is the default output, with CSS injected [22].
  Animated SVG exists for boards [21][22]. Whether fonts are embedded: not
  verified. PNG export has "no external dependencies" [22].
- **Without Node.js.** Yes. D2 is Go. It can be used as a Go library
  (`d2lib`) [17].
- **Plain HTML and vanilla JS.** The output SVG fits. Interaction must be
  added by your own JavaScript.
- **Maintenance.** v0.11.0 released 2026-12-09 [61].

### PR Lens

- **What it is.** Packages: `@coldtea/pr-lens-schema` (the document
  format), `@coldtea/pr-lens-renderer` (JSON to SVG), `@coldtea/pr-lens-cli`
  (uses a model key to read a diff), plus CI integrations [1].
- **Document format (`GraphDoc`).** Fields: `schemaVersion`,
  `kind: "graph"`, `title`, `summary`, `lenses`, `provenance`, `lanes`,
  `nodes`, `edges`, `flows`, `dataModel`, `stats`, `views`, `walkthrough`,
  `layout` [2]. A node has `id`, `label`, `kind`, `delta`, `lane`, optional
  `group`, `subtitle`, `summary`, `files`, `badges` [2]. An edge has `id`,
  `from`, `to`, `kind`, `delta`, `label`, `emphasis`
  (`normal`/`hero`/`muted`), `animated` [2]. `delta` is one of `added`,
  `modified`, `removed`, `unchanged` [2]. `views` are a drill-down tree
  drawn as nested `<details>` blocks [2]. A `PatchDoc` moves a stored graph
  forward as pull requests merge [2]. Lenses: `architecture`, `data-flow`,
  `data-model` [2].
- **Changed and impact.** Static: yes. Each delta gets a coloured outline
  and badge; removed parts are ghosted and struck through [3]. Impact is
  not computed by the renderer. The author must mark it, for example with
  `delta` or `emphasis` [2]. No hover.
- **Click, collapse, zoom.** In the SVG: no; the SVG has "no script" [3].
  Drill-down uses `<details>` views [2]. A walkthrough can be rendered as
  one animated SVG whose camera moves between diagrams [3]. The interactive
  canvas is hosted at prlens.dev; a private server can implement the canvas
  API [4]. The canvas front end is not in the public repository (only
  `packages/` with action, agent-skill, bitbucket-pipe, cli,
  gitlab-component, renderer, schema) [1].
- **Layout.** Lanes of cards. Every lane has the same fixed width. Depth is
  the longest path from a source, counted inside a lane. Text is measured
  from a table, so output is byte-for-byte stable [3]. One nesting level
  only: lane, then optional group [2]. Caps: 256 nodes, 512 edges, 16
  lanes, 32 views [2]. Quality for 200 nodes: not verified.
- **GitHub.** Designed for it. Light and dark SVGs paired with
  `<picture>`; animation uses SMIL [3]. See finding 3 on animation.
- **One offline file.** Yes. Each SVG is self-contained: no script, no
  external stylesheet, no font file [3].
- **Without Node.js.** No. The renderer is TypeScript. Its root entry
  imports `node:crypto` (seen in `src/manifest.ts` of the published
  package) [3]. A Rust or Go tool could write the `GraphDoc` JSON and call
  the renderer through Node.js.
- **Can it be a library?** Yes. `parseGraphDoc`, `render`, `renderAll` and
  `renderWalkthroughEmbed` are documented exports. `render` also returns an
  `atlas` of where each node and edge landed [2][3].
- **Licence and maintenance.** MIT [1]. CLI 0.15.3 (2026-11-24), renderer
  0.6.3 (2026-11-16), schema 0.10.0 (2026-11-07) [5]. Last push 2026-12-03
  [61].

### LikeC4

- **Changed and impact.** Static: yes, with colours and per-view style
  rules (`style * { color muted }`) [26][27]. Whether a style can select by
  tag: not shown on the styling page [27]. Hover or click: the viewer has
  element details, a relationship browser and relationship details
  (`enableElementDetails`, `enableRelationshipBrowser`) [28].
- **Click, collapse, zoom.** Yes. A scoped view (`view of <element>`)
  becomes the element's default view, and a click navigates to it [26].
  Dynamic and deployment views exist [26].
- **Layout.** Graphviz, as bundled WASM or a local `dot` binary [25].
- **GitHub.** No native render. It can generate Mermaid, DOT, D2 and
  PlantUML per view (`likec4 gen`) [25].
- **One offline file.** Yes. `likec4 build --output-single-file` makes "a
  single self-contained HTML file" [25].
- **Without Node.js.** No. It installs and runs through npm, pnpm, yarn or
  bun [25]. The input is the LikeC4 DSL, so a tool would write DSL files.
- **Plain HTML and vanilla JS.** The output works as plain HTML. Inside, it
  is React plus `@xyflow/react` [28]. `likec4 gen webcomponent` gives a Web
  Component [25].
- **Licence and maintenance.** MIT. v1.61.1 released 2026-11-23 [29][61].

### Structurizr

- **Changed and impact.** Static: yes, with element styles by tag
  (`element <tag> { background … }`) [34]. Interactive: tooltips, tag
  filters and "perspectives" in the viewer [32].
- **Click, collapse, zoom.** Double-click opens the next level of detail
  (for example context → container) [32]. Zoom and animation exist [32].
- **Layout.** `autoLayout [tb|bt|lr|rl] [rankSeparation] [nodeSeparation]`
  [34]. Which engine does the layout: not verified.
- **GitHub.** No native render. Exports PlantUML, C4-PlantUML, Mermaid,
  WebSequenceDiagrams, static site, PNG and SVG [31].
- **One offline file.** The static site export is a folder (for example
  `index.html` and `js/structurizr-embed.js`), not one file [33]. Offline
  use: not verified.
- **Without Node.js.** Yes; it is a Java (Maven) project with a Docker image
  for `local` [30]. A Java runtime is needed: not verified as a stated
  requirement.
- **Plain HTML and vanilla JS.** The static site is HTML and JavaScript;
  its internals were not checked.
- **Licence and maintenance.** The new `structurizr/structurizr` repository
  is Apache-2.0; release v2026.10.26 [30][61]. The old `cli`, `lite` and
  `java` repositories are archived [35]. `server` needs a licence when used
  through the prebuilt binaries [31].

### Graphviz (`dot` binary)

- **Changed and impact.** Static: yes. The `class` attribute puts CSS class
  names on node, edge and cluster SVG elements [39]. `URL` makes nodes,
  edges and clusters clickable in SVG [38]. Hover highlight needs your own
  JavaScript on the SVG.
- **Click, collapse, zoom.** Links only. No collapse or zoom.
- **Layout.** Clusters are subgraphs named `cluster…`. They form a strict
  hierarchy and can be laid out recursively [40]. Quality for 20–200 nodes
  was not measured here.
- **GitHub.** No native render. SVG as an image, without scripts [7][10].
- **One offline file.** Yes, SVG.
- **Without Node.js.** Yes. A native binary; or Go `go-graphviz`, which
  embeds Graphviz as WASM (MIT wrapper, EPL for the WASM; last release
  v0.2.9 of 2024-10-27) [60]; or Rust `graphviz-pure-layout`, a pure Rust
  port (EPL-2.0, first published 2026-10-20) [58]. Rust `petgraph` writes
  DOT text through its `dot` module but does no layout [57].
- **Licence and maintenance.** EPL-2.0 [36]. Latest stable 16.1.2 [37].

### Viz.js and d3-graphviz (Graphviz in the browser)

- **Viz.js** is Graphviz built with Emscripten [41]. In package 3.32.0,
  `dist/viz-global.js` is one 1.3 MB file and there is no separate `.wasm`
  file, so the WASM is inlined (seen in the published package) [41]. It
  reports Graphviz 16.1.3 [41]. MIT. Released 2026-12-09 [61].
- **d3-graphviz** renders DOT with `@hpcc-js/wasm`, animates transitions
  between graphs and supports pan and zoom [42]. It needs D3 and
  `@hpcc-js/wasm` [42]. `@hpcc-js/wasm` is Apache-2.0 and was released
  2026-12-08 [43][61]. BSD-3-Clause. Last release v5.6.0 of 2024-08-18
  [61]. Animated transitions could show "changed since last look".
- **Fit.** Both work with a script tag. Both give the same SVG features as
  Graphviz, so hover and click logic is your own JavaScript.

### ELK and elkjs (layout engine only)

- **What it is.** "A graph layout engine *only*" — no rendering [44]. Use
  `elk.bundled.js` with a script tag and the global `ELK` class [44]. The
  file is about 1.6 MB [15].
- **Nesting.** Nodes nest through `children` [44].
  `hierarchyHandling: INCLUDE_CHILDREN` lays out a node and all its
  descendants in one run [45]. Algorithms include `layered`, `stress`,
  `mrtree`, `radial`, `force`, `disco` [44].
- **Without Node.js.** Yes. Go: `elk-go` (used by D2) [23][24]. Rust:
  `elk-layout`, "pure Rust port" with an elkjs-compatible JSON API,
  first published 2026-10-19 [58].
- **Licence and maintenance.** elkjs: `EPL-2.0 OR GPL-3.0-or-later` [46].
  0.12.2 released 2026-11-25 [46][61]. EPL-2.0 is a weak copyleft licence;
  it matters if ELK code is shipped inside archiframe.

### dagre (layout engine only)

- **What it is.** Layout only; "rendering agnostic" [47]. Options include
  `rankdir`, `nodesep`, `ranksep` [47]. Clustering follows Sander's work
  [47].
- **Known limit.** React Flow's docs say dagre breaks the layout when a node
  in a sub-flow connects to a node outside it (open issue) [50].
- **Without Node.js.** Yes. Go: `dagro` (MIT; compound graphs; no
  per-cluster direction) [24]. Rust: `dugong` (MIT or Apache-2.0) and
  `dagre` crates [58].
- **Licence and maintenance.** MIT. Only `@dagrejs/dagre` is updated; it is
  at 3.1.4 (2026-11-24). The old `dagre` package stopped at 0.8.5 (2019)
  [47][15].

### Cytoscape.js

- **Changed and impact.** Yes, static and interactive. Stylesheets with
  selectors [48]. Events such as `tap` [48]. Traversal functions
  `nodes.successors()`, `nodes.predecessors()`, `incomers()`, `outgoers()`
  give the impact set directly [48].
- **Click, collapse, zoom.** Click: yes. Zoom and pan: yes, built in [48].
  Collapse: through the `cytoscape-expand-collapse` extension (MIT, last
  release 2024-08-28) [49]. Levels: compound nodes (`parent`) [48].
- **Layout.** Built-in layouts plus extensions for ELK, dagre, fCoSE, Cola
  and Klay [48]. `cytoscape-elk` 2.4.0 and `cytoscape-dagre` 4.1.0 were
  released 2026-11-10 [49].
- **GitHub.** No.
- **One offline file.** Yes. "No external dependencies"; one
  `cytoscape.min.js` of about 444 KB [48][15]. It draws on a canvas, so the
  result is not an SVG [48]. Image export is PNG or JPG (`cy.png()`) [48].
- **Without Node.js.** Yes, if the CLI writes JSON into an HTML template.
- **Plain HTML and vanilla JS.** Yes.
- **Licence and maintenance.** MIT. 3.35.1 released 2026-12-09 [48][61].

### React Flow, Svelte Flow (xyflow)

- **Changed and impact.** Yes, with custom node components and your own
  state.
- **Click, collapse, zoom.** Yes; sub flows give nesting [50].
- **Layout.** None built in. Docs point to dagre, d3-hierarchy, d3-force
  and elkjs. Only dagre and ELK support sub-flows; ELK also routes edges
  [50].
- **One offline file and no framework.** No. Packages exist for React,
  Svelte and Vue only; no vanilla version [51]. A build step is needed to
  make one file.
- **Licence and maintenance.** MIT [51]. `@xyflow/react` 13.1.0 and
  `@xyflow/svelte` 2.1.0 released 2026-12-10 [61].

### Sigma.js

- **What it is.** A WebGL renderer for large graphs, built on graphology.
  Pan, zoom and hover work out of the box. Works with vanilla JS [52].
- **Limits.** The site mentions no nested groups or compound nodes [52].
  Layouts come from graphology [52]. This suits big flat networks more
  than nested architecture.
- **Licence and maintenance.** MIT. 4.0.6 released 2026-11-10 [52][61].

### D3 force layouts

- **What it is.** A physics simulation updated by "tick" events [53].
  Forces: center, collide, link, many-body, position [53].
- **Limits.** No grouping or clustering is described [53]. React Flow's
  docs say d3-force does not support sub-flows [50]. A simulation does not
  give a stable, layered picture.
- **Licence and maintenance.** ISC. d3-force 3.0.1 (2026-11-03) [53][61].

### Excalidraw and tldraw (canvases)

- **Excalidraw.** A whiteboard and a React component. Exports PNG, SVG and
  `.excalidraw` JSON [54]. No automatic layout is described. It can turn
  Mermaid into shapes [54]. MIT. Last release v0.18.1 (2026-04-21) [61].
- **tldraw.** Works in production "only when provided with a valid and
  active license key"; hobby licences carry a watermark [55]. React-based
  (its only example is a React component) [55]. Last release 5.7.0
  (2026-12-02) [61].
- **Fit.** Both are drawing tools, not generated, laid-out views. Both need
  React.

### Hand-written SVG with vanilla JavaScript on top of a layout engine

- **Changed and impact.** Anything is possible. "Changed" is a CSS class.
  Impact is a precomputed list of dependents per node, shown on hover or
  click with CSS classes.
- **Click, collapse, zoom.** All possible, but you build each one. Zoom by
  changing the SVG `viewBox` [62]. Collapse can be swapped layouts or
  `<details>`-style panels [63].
- **Layout.** From an engine:
  - at generation time in Rust or Go (`elk-layout`, `elk-go`, `dagro`,
    `dugong`, Graphviz) [23][24][58][60], so the HTML only reads
    coordinates; or
  - in the browser with `elk.bundled.js` [44].
- **GitHub.** The same SVG, without the script, can be the markdown image.
  Scripts do not run on GitHub [7][10][11].
- **One offline file.** Yes. Inline the SVG, CSS, JavaScript and data.
- **Without Node.js.** Yes, if layout runs in Rust or Go.
- **Plain HTML and vanilla JS.** Yes. This is the closest fit.
- **Cost.** All interaction code is archiframe's own to write and test.

### Rust and Go layout and rendering libraries

Data from crates.io and GitHub on 2026-12-11 [58][61].

| Library | Language | What it gives | Licence | First / last release | Note |
| --- | --- | --- | --- | --- | --- |
| `layout-rs` | Rust | DOT parser, layout, SVG | MIT | 2022-10 / 2025-04 | Parses subgraphs but the builder only visits them; no cluster boxes found in source [56] |
| `petgraph` | Rust | Graph type, DOT text output | MIT or Apache-2.0 | — / 2025-09 | No layout [57] |
| `elk-layout` | Rust | ELK port, elkjs JSON API | EPL-2.0 or GPL-3.0 | 2026-10 / 2026-12 | Young; about 2.6k downloads |
| `dugong`, `manatee` | Rust | dagre port; COSE/fCoSE port | MIT or Apache-2.0 | 2026-02 / 2026-12 | Part of `merman` [16] |
| `merman` | Rust | Mermaid 12.4.1 to SVG, headless | Apache-2.0 or MIT | — / 2026-12 | Zed uses it [16] |
| `dagre` | Rust | dagre port | not checked | — / 2026-10 | |
| `rust-sugiyama` | Rust | Sugiyama coordinates | not checked | — / 2025-09 | |
| `graphlay` | Rust | Layered layout and SVG | MIT or Apache-2.0 | 2026-10 / 2026-11 | Young |
| `graphviz-pure-layout` | Rust | Graphviz engines in Rust | EPL-2.0 | 2026-10 / 2026-11 | Young |
| `elk-go` | Go | ELK port | EPL-2.0 | — / 2026-11 | Used by D2 [23][24] |
| `dagro` | Go | dagre port | MIT | — / 2026-11 | Used by D2 [24] |
| `go-graphviz` | Go | Graphviz as embedded WASM | MIT + EPL | — / 2024-10 | [60] |
| `d2lib` | Go | Full D2 pipeline to SVG | MPL-2.0 | — / 2026-12 | [17] |

### Other options found

- **AntV G6** (MIT, 5.1.1, 2026-05-08) [59][61]. "Combos" hold nodes and
  sub-combos. The `collapse-expand` behaviour collapses a combo on
  double-click, and outside edges then attach to the combo [59]. Which
  layouts support combos: not stated [59]. Works without a framework: not
  verified.
- **JointJS** (`@joint/core`, MPL-2.0, 4.3.5, 2026-12-02) with a
  directed-graph layout module [61]. Not studied further.
- **vis-network** (Apache-2.0 or MIT, 10.1.7, 2026-12-09) [61]. Not
  studied further.
- **svg-pan-zoom** (BSD-2-Clause, 3.6.2, 2024-10-20) adds pan and zoom to
  any SVG [61]. Useful with Graphviz, D2 or Mermaid SVG.

## Comparison table

Legend: **Yes**, **Part** (partly, or with your own code or an extension),
**No**, **?** (not verified).

| Option | Changed / impact highlight | Click and zoom between levels | Renders on GitHub | One offline file | No Node.js at generation | Fits plain HTML / vanilla JS | Licence |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Mermaid flowchart | Static yes; hover Part | Part (click needs `loose`; static collapse) | Yes, in markdown | Yes (inline 5.8 MB script) | Yes (text); `merman` for SVG | Yes | MIT |
| Mermaid C4 | Part (no custom tags) | No (`$link` unsupported) | Yes? | Yes | Yes | Yes | MIT |
| Mermaid architecture-beta | ? (icons only) | No | ? | Yes | Yes | Yes | MIT |
| D2 | Static yes; tooltips | Part (links, boards) | Image only, no script | Yes (SVG) | Yes (Go) | Yes (SVG output) | MPL-2.0; TALA closed, paid |
| PR Lens | Static yes (4 deltas); impact by hand | No in SVG; hosted canvas only | Image only (SMIL disputed) | Yes (SVG) | No (TypeScript) | Yes (SVG output) | MIT |
| LikeC4 | Yes (styles, details, relationship browser) | Yes | No (exports Mermaid) | Yes (`--output-single-file`) | No | No (React inside) | MIT |
| Structurizr | Static yes; tooltips, filters | Yes (double-click) | No (exports Mermaid) | No (folder) | Yes (Java) | ? | Apache-2.0 |
| Graphviz `dot` | Static yes (`class`) | Part (links) | Image only | Yes (SVG) | Yes | Yes (SVG output) | EPL-2.0 |
| Viz.js / d3-graphviz | Part (own JS) | Part (d3-graphviz pan/zoom) | No | Yes (Viz.js 1.3 MB) | Yes (DOT text) | Yes | MIT / BSD-3 |
| elkjs (layout only) | n/a | n/a | n/a | Yes (1.6 MB) | Yes (Go and Rust ports) | Yes | EPL-2.0 or GPL-3.0 |
| dagre (layout only) | n/a | n/a | n/a | Yes (108 KB) | Yes (Go and Rust ports) | Yes | MIT |
| Cytoscape.js | Yes (selectors, successors) | Yes (collapse via extension) | No | Yes (444 KB) | Yes (JSON in template) | Yes | MIT |
| React / Svelte Flow | Yes (own code) | Yes | No | No (build step) | Yes (JSON) | No | MIT |
| Sigma.js | Yes (hover) | Part (no groups) | No | Yes? | Yes (JSON) | Yes | MIT |
| D3 force | Part (own code) | Part | No | Yes | Yes | Yes | ISC |
| Excalidraw / tldraw | Part (manual) | Part | No | No | ? | No (React) | MIT / commercial |
| Hand-written SVG + JS | Yes (own code) | Yes (own code) | Image only, no script | Yes | Yes | Yes | archiframe's own |
| AntV G6 | Yes? | Yes (combo collapse) | No | ? | Yes (JSON) | ? | MIT |

## Options for the markdown view

GitHub runs no script in markdown or SVG [7][10][11]. So the markdown view
is static everywhere. "Changed" and "impact" must be drawn as colours, and
"levels" must be separate pages or `<details>` sections [63][64].

1. **Mermaid flowchart in fenced code blocks.**
   - For: the only format GitHub draws natively [6]. Plain text, so diffs
     are readable and the CLI writes text only. `classDef` marks "changed"
     and "impact" [12]. ELK layout by default [12]. Many editors also
     preview Mermaid (not checked per editor).
   - Against: GitHub's Mermaid version and `click` behaviour are not
     verified [6]. Collapse is fixed in the source [12]. Large graphs may
     get hard to read; not measured. The layout is done in the reader's
     browser, so it can change when GitHub updates Mermaid.
2. **Pre-rendered SVG files shown with `<img>` or `<picture>`** (from D2,
   Graphviz, PR Lens, or archiframe's own SVG writer).
   - For: archiframe controls layout and style fully. Stable output can be
     committed and diffed as a file. Light and dark pairs with
     `<picture>` [3][64]. Works in any markdown viewer that shows images.
   - Against: binary-like diffs. No script and no hover [7][10][11]. Must be
     regenerated when code changes. Animation on GitHub is disputed [3][7].
3. **PR Lens documents rendered to SVG.**
   - For: a ready, tested renderer made for GitHub. Four-state `delta`
     matches "changed" [2][3]. Deterministic layout [3].
   - Against: needs Node.js [3]. Lane layout with one nesting level; caps of
     256 nodes and 16 lanes [2]. Impact is not computed [2]. Designed for
     one pull request, not a whole repository map (a stored map is
     supported, but carries no walkthrough) [2].
4. **Mermaid or D2 text plus a committed SVG.** Both can come from one
   model. This costs two outputs but gives readable source and a fixed
   picture.

## Options for the interactive view

Each realistic candidate can be one HTML file that works offline.

1. **Hand-written SVG + vanilla JS, with layout computed in Rust or Go.**
   - For: closest fit to plain HTML and vanilla JS. No runtime layout
     cost. The same SVG can also serve the markdown view. Full control of
     "changed", "impact", click, collapse and zoom.
   - Against: archiframe writes and tests every interaction. The Rust and
     Go layout ports are young [58]; ELK ports carry EPL-2.0 [23][58].
2. **Hand-written SVG + vanilla JS, with `elk.bundled.js` in the page.**
   - For: mature ELK with good nesting support [44][45]. Layout can re-run
     when a group is collapsed.
   - Against: about 1.6 MB of script [15]. EPL-2.0 or GPL-3.0 code inside
     the shipped file [46].
3. **Cytoscape.js (with `cytoscape-elk` or `cytoscape-dagre`).**
   - For: built-in click, hover, zoom, pan, compound nodes, and
     `successors()` / `predecessors()` for impact [48]. One small script,
     no dependencies [48]. MIT [48].
   - Against: canvas, not SVG, so the markdown view needs a second
     renderer [48]. The expand-collapse extension was last released in 2024
     [49].
4. **Graphviz SVG + Viz.js or d3-graphviz + own JavaScript.**
   - For: one DOT model for both views. Viz.js is one file with WASM inlined
     [41]. d3-graphviz animates between graphs [42]. Graphviz `class`
     attributes make CSS highlighting easy [39].
   - Against: d3-graphviz was last released in 2024-08 [61]. Interaction is
     own code. Graphviz is EPL-2.0 [36].
5. **Mermaid in the page (`mermaid.min.js` inlined).**
   - For: the same source as the markdown view [12].
   - Against: about 5.8 MB script [15]. Interaction needs
     `securityLevel: 'loose'` or own code on the output [12]. Collapse is
     not interactive [12].
6. **LikeC4 single-file build.**
   - For: rich viewer with levels, element details and relationship
     browser out of the box [25][26][28].
   - Against: needs Node.js at generation time and a DSL as input [25].
     React inside [28]. Does not meet the "no framework" preference.
7. **D2 SVG plus own JavaScript.**
   - For: Go library, open ELK and dagre engines in Go [17][23][24].
     Tooltips and links built in [20].
   - Against: no hover-highlight logic; boards are separate diagrams
     [20][21]. TALA, the architecture-focused engine, is closed and its
     repository is archived [19].

Options that do not fit the stated preferences: React Flow and Svelte Flow
(framework and build step) [51], Excalidraw and tldraw (framework, no
automatic layout, tldraw licence key) [54][55], Structurizr (Java, folder
output) [30][33], Sigma.js and D3 force (no nested groups) [52][53].

## Sources

1. PR Lens repository and README, MIT licence. https://github.com/coldteadotai/pr-lens
2. `@coldtea/pr-lens-schema` 0.10.0 — README and `dist/graph.js`, `dist/primitives.js` in the published package. https://registry.npmjs.org/@coldtea/pr-lens-schema
3. `@coldtea/pr-lens-renderer` 0.6.3 — README and `src/` in the published package. https://registry.npmjs.org/@coldtea/pr-lens-renderer
4. PR Lens canvas API. https://github.com/coldteadotai/pr-lens/blob/main/docs/canvas-api.md
5. npm registry, `@coldtea/pr-lens-cli`, `-renderer`, `-schema` (versions, dates, MIT). https://registry.npmjs.org/@coldtea/pr-lens-cli
6. GitHub Docs — Creating diagrams. https://docs.github.com/en/get-started/writing-on-github/working-with-advanced-formatting/creating-diagrams
7. GitHub Docs — Working with non-code files (SVG, `.mmd`). https://docs.github.com/en/repositories/working-with-files/using-files/working-with-non-code-files
8. GitHub Blog — Include diagrams in your Markdown files with Mermaid. https://github.blog/developer-skills/github/include-diagrams-markdown-files-mermaid/
9. github/markup README (HTML sanitization step). https://github.com/github/markup
10. Response headers of `raw.githubusercontent.com`, checked with `curl -I` on 2026-12-11 (own observation). Example: https://raw.githubusercontent.com/coldteadotai/pr-lens/main/README.md
11. MDN — SVG as an image. https://developer.mozilla.org/en-US/docs/Web/SVG/Guides/SVG_as_an_image
12. Mermaid — Flowchart syntax (click, classDef, collapse, ELK default in v12, edge animation). https://mermaid.js.org/syntax/flowchart.html
13. Mermaid — C4 diagrams. https://mermaid.js.org/syntax/c4.html
14. Mermaid — Architecture diagrams. https://mermaid.js.org/syntax/architecture.html
15. npm registry and jsDelivr file listings (versions, dates, bundle sizes) for mermaid, elkjs, cytoscape, @dagrejs/dagre, dagre. https://registry.npmjs.org/mermaid , https://data.jsdelivr.com/v1/packages/npm/mermaid@12.4.1
16. merman — Mermaid in Rust, headless. https://github.com/Latias94/merman
17. D2 repository (MPL-2.0, `d2lib`). https://github.com/d2lang/d2
18. D2 — Layout engines. https://d2lang.com/tour/layouts/
19. TALA repository (closed source, archived). https://github.com/terrastruct/TALA
20. D2 — Interactive (tooltips, links). https://d2lang.com/tour/interactive/
21. D2 — Composition (layers, scenarios, steps). https://d2lang.com/tour/composition/
22. D2 — Exports. https://d2lang.com/tour/exports/
23. D2 ELK layout NOTICE and `go.mod`. https://github.com/d2lang/d2/blob/master/d2layouts/d2elklayout/NOTICE.txt , https://github.com/d2lang/d2/blob/master/go.mod
24. elk-go and dagro (native Go ports). https://github.com/d2lang/elk-go , https://github.com/d2lang/dagro
25. LikeC4 — CLI. https://likec4.dev/tooling/cli/
26. LikeC4 — Views. https://likec4.dev/dsl/views/
27. LikeC4 — Styling. https://likec4.dev/dsl/styling/
28. `@likec4/diagram` 1.61.1 README and dependencies; `LikeC4View` type declarations. https://cdn.jsdelivr.net/npm/@likec4/diagram@1.61.1/README.md , https://cdn.jsdelivr.net/npm/@likec4/diagram@1.55.0/dist/LikeC4View.d.ts
29. LikeC4 repository (MIT). https://github.com/likec4/likec4
30. Structurizr repository (Apache-2.0). https://github.com/structurizr/structurizr
31. Structurizr documentation home (commands, licensing, exports). https://docs.structurizr.com/
32. Structurizr — Diagram viewer. https://docs.structurizr.com/server/diagrams/viewer
33. Structurizr — Static site export. https://docs.structurizr.com/export/static-site
34. Structurizr — DSL language reference. https://docs.structurizr.com/dsl/language
35. Archived Structurizr repositories (GitHub API `archived: true`). https://github.com/structurizr/cli , https://github.com/structurizr/lite , https://github.com/structurizr/java
36. Graphviz — License. https://graphviz.org/license/
37. Graphviz — Download. https://graphviz.org/download/
38. Graphviz — `URL` attribute. https://graphviz.org/docs/attrs/URL/
39. Graphviz — `class` attribute. https://graphviz.org/docs/attrs/class/
40. Graphviz — DOT language (clusters). https://graphviz.org/doc/info/lang.html
41. Viz.js repository and `@viz-js/viz` 3.32.0 published package contents. https://github.com/mdaines/viz-js
42. d3-graphviz repository. https://github.com/magjac/d3-graphviz
43. hpcc-js-wasm repository. https://github.com/hpcc-systems/hpcc-js-wasm
44. elkjs repository README. https://github.com/kieler/elkjs
45. ELK — `hierarchyHandling` option. https://eclipse.dev/elk/reference/options/org-eclipse-elk-hierarchyHandling.html
46. npm registry, elkjs (licence `EPL-2.0 OR GPL-3.0-or-later`). https://registry.npmjs.org/elkjs
47. dagre README and wiki. https://github.com/dagrejs/dagre , https://github.com/dagrejs/dagre/wiki
48. Cytoscape.js documentation. https://js.cytoscape.org/ (see `#nodes.successors`)
49. npm registry, cytoscape-expand-collapse, cytoscape-elk, cytoscape-dagre. https://registry.npmjs.org/cytoscape-expand-collapse
50. React Flow — Layouting overview. https://reactflow.dev/learn/layouting/layouting
51. xyflow repository. https://github.com/xyflow/xyflow
52. sigma.js website. https://www.sigmajs.org/
53. d3-force documentation. https://d3js.org/d3-force
54. Excalidraw repository. https://github.com/excalidraw/excalidraw
55. tldraw — License. https://tldraw.dev/community/license
56. layout-rs repository and `layout/src/gv/builder.rs`. https://github.com/nadavrot/layout
57. petgraph `dot` module and repository. https://docs.rs/petgraph/latest/petgraph/dot/index.html , https://github.com/petgraph/petgraph
58. crates.io API for elk-layout, dugong, manatee, graphviz-pure-layout, graphlay, layout-rs, dagre, rust-sugiyama. https://crates.io/crates/elk-layout , https://crates.io/crates/dugong , https://crates.io/crates/graphviz-pure-layout
59. AntV G6 — Combo overview; npm `@antv/g6`. https://g6.antv.antgroup.com/en/manual/element/combo/overview
60. go-graphviz repository. https://github.com/goccy/go-graphviz
61. GitHub REST API `repos/{owner}/{repo}` and `releases/latest`, and the npm registry, read 2026-12-11 (release dates, archive state). https://api.github.com/repos/d2lang/d2/releases/latest
62. MDN — `viewBox` attribute. https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Attribute/viewBox
63. GitHub Docs — Organizing information with collapsed sections (`<details>`). https://docs.github.com/en/get-started/writing-on-github/working-with-advanced-formatting/organizing-information-with-collapsed-sections
64. GitHub Docs — Basic writing and formatting syntax (`<picture>` supported, relative links). https://docs.github.com/en/get-started/writing-on-github/getting-started-with-writing-and-formatting-on-github/basic-writing-and-formatting-syntax
