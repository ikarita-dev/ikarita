---
type: Ticket
title: "Which tools can draw an interactive architecture view?"
description: "Which tools or libraries can draw an architecture view that a reader can explore, and what are the limits of each?"
x-wayfinder-type: research
x-wayfinder-status: resolved
x-wayfinder-blocked-by: []
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-12T09:54:28+09:00" }
verified: { by: "human:adusingi", at: "2026-12-13T10:29:16+09:00" }
---

## Question

Which tools or libraries can draw an architecture view that a reader can explore, and what are the limits of each?

Cover at least Mermaid, D2, PR Lens (its document format and licence), LikeC4, Structurizr, Graphviz, ELK layout, Cytoscape.js, React Flow, and a hand-written SVG with vanilla JavaScript. For each one establish:

- Can a node be marked as "changed", and can the nodes it impacts be highlighted?
- Can the reader click a node for details and zoom between levels?
- Does GitHub show it inside markdown?
- Can it ship as one self-contained file that works offline?
- Licence and maintenance.

The owner prefers plain HTML, vanilla JavaScript and CSS. Note which options fit that.

## Answer

Resolved 2026-12-11. Full findings with sources: branch
`research/interactive-view-tools`, file `docs/research/interactive-view-tools.md`
(commit `6729f52`). The branch is never merged. The research names candidates
and does not pick a winner; the owner decides in the prototype ticket.

**What GitHub allows:**

- GitHub draws only Mermaid inside markdown. Every other tool reaches GitHub
  as an image file.
- GitHub runs no script in any SVG. So the markdown view is static: it can
  colour "changed" and "impacted" parts, but it cannot react to hover or click.

**Comparison:**

| Option | Changed and impact | Click and levels | On GitHub | One offline file | No Node.js to generate | Plain HTML and vanilla JS | Licence |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Mermaid flowchart | Static | Partly | Yes, in markdown | Yes | Yes | Yes | MIT |
| D2 | Static | Links only | As an image | Yes | Yes (Go) | Yes | MPL-2.0 |
| PR Lens | Static | No | As an image | Yes | No | Yes (SVG) | MIT |
| LikeC4 | Yes | Yes | No | Yes | No | No (React) | MIT |
| Structurizr | Yes | Yes | No | No | Yes (Java) | Not verified | Apache-2.0 |
| Graphviz, Viz.js | Needs own JavaScript | Partly | As an image | Yes | Yes | Yes | EPL-2.0, MIT |
| Cytoscape.js | Yes | Yes | No | Yes | Yes | Yes | MIT |
| React Flow, Svelte Flow | Yes | Yes | No | No | Yes | No | MIT |
| Hand-written SVG and vanilla JavaScript | Yes (own code) | Yes (own code) | As an image | Yes | Yes | Yes | ikarita's own |

**Candidates for the markdown view:** Mermaid flowchart blocks; SVG files drawn
ahead of time (D2, Graphviz, or ikarita's own); PR Lens SVG. Levels come
from `<details>` sections and linked pages.

**Candidates for the interactive view:** hand-written SVG and vanilla
JavaScript with the layout computed in Rust or Go; the same with
`elk.bundled.js` in the page; Cytoscape.js; Graphviz SVG with Viz.js; Mermaid
in the page; a LikeC4 single-file build (uses React, so it does not fit the
owner's preference).

**Facts later tickets depend on:**

- Mermaid v12 uses ELK layout by default. A subgraph can be collapsed only in
  the source, not by a click. Mermaid C4 has no automatic layout, and the
  `architecture-beta` diagram documents no colour styling.
- PR Lens is MIT and usable as a library. Each node has a `delta` (added,
  modified, removed, unchanged). Limits: 256 nodes, 16 lanes, one level of
  nesting, needs Node.js, static SVG with no script. It does not compute
  impact. Its interactive canvas is a hosted service whose code is not public.
- D2 runs ELK and dagre as native Go code. TALA, its architecture layout
  engine, is closed source and paid.
- Rust has new layout ports (`elk-layout`, `dugong`, `graphviz-pure-layout`)
  and `merman`, which draws Mermaid without a browser. Most are under two
  months old.

**Not verified:** whether SVG animation plays on GitHub. GitHub's documents
say it does not; PR Lens says its animation plays in a pull request comment.

## Related

- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
