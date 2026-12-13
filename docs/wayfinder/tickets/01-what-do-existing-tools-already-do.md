---
type: Ticket
title: "What do existing tools already do?"
description: "For each existing tool that tries to give a view of a codebase's architecture, what does it do today against the four questions of the brief?"
x-wayfinder-type: research
x-wayfinder-status: resolved
x-wayfinder-blocked-by: []
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-11T15:48:40+09:00" }
verified: { by: "human:adusingi", at: "2026-12-13T10:29:16+09:00" }
---

## Question

For each existing tool that tries to give a view of a codebase's architecture, what does it do today against the four questions of the brief?

For each tool in [Prior art](/prior-art.md), and any other serious tool found on the way, establish from primary sources:

- Is it maintained, and under which licence?
- Does it work on Rust and Go repositories?
- Does it need manual description of the architecture, or does it find the structure itself?
- How does its output stay current when the code changes?
- Does it show what changed, and what a part impacts?
- What is its output: markdown, diagrams as text, an interactive view?

End with a table of tool against the four questions, and name the gaps that no tool covers.

## Answer

Resolved 2026-12-11. Full findings with 60 primary sources, 27 tools: branch
`research/existing-tools`, file `docs/research/existing-tools.md` (commit
`c304d22`). The branch is never merged.

**No existing tool answers the four questions for Rust and Go.** The tools
fall into five families:

| Family | Examples | Current view | What a part does | What changed | Impact | Rust and Go | Manual setup |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Architecture as code | Structurizr, LikeC4, IcePanel, Backstage | No: written by hand, so it drifts | By hand | No | Edges by hand | No | A model written by hand |
| Wikis and diagrams by a language model | DeepWiki, deepwiki-open, GitDiagram, CodeViz, Google Code Wiki, OpenWiki | Only when regenerated (OpenWiki: scheduled CI) | Language model | No | No | Not verified | None |
| Views of one pull request | PR Lens, CodeRabbit | Per pull request only; no standing map | Partly | Yes, per pull request | Guessed by a language model | Not verified | Optional |
| Code graphs for coding agents | CodeGraph, GitNexus, codebase-memory-mcp, code-review-graph, Understand-Anything | Yes: file watcher or git hook | Mostly no | Mostly yes | Yes: callers and dependents | Yes | None |
| Classic static tools | dependency-cruiser, madge, goda, go-callvis, cargo-modules | On demand or CI | No | dependency-cruiser only | dependency-cruiser and goda | One language each | None |

**Notes on single tools:**

- dependency-cruiser has the best change model (`--affected` since a git
  revision, `--reaches`), but reads only JavaScript and TypeScript.
- The code graphs for agents are the closest family. They work at symbol
  level and are built for agents to query, not for a person to look at.
  GitNexus is PolyForm Noncommercial, so it is not open source.
- Structurizr can find parts by itself only for Java.
- CodeSee is gone. Sourcetrail forks do not support Rust or Go. Swimm now
  targets COBOL and mainframe modernisation.

**Gaps no tool covers:**

1. A "since you last looked" marker for each developer. Tools compare only
   with a git revision, a pull request base or the last run.
2. Grouping Rust or Go code into named architecture parts with stable
   identifiers, without a language model or a model written by hand.
3. Staying current without something a person must remember. No tool fails
   CI when the committed map is out of date.
4. Dependents computed from real code at the architecture level, drawn as a
   diagram.
5. For Rust or Go: both markdown diagrams in the repository and an
   interactive view, from one computed model.
6. "What each part does" that is neither written by hand (drifts) nor an
   unchecked language-model text. Only OpenWiki links claims to source
   evidence and checks them again.

**Not verified:** Rust and Go support of the tools that use a language model
(DeepWiki, CodeViz, PR Lens, OpenWiki). Their documents do not list languages.

## Related

- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
