---
type: Brief
title: archiframe brief
description: The problem archiframe solves, the four questions it answers, and the constraints the owner has fixed. Confirmed by the owner as correct on 2026-12-11.
status: confirmed
tags: [archiframe, brief, architecture, visualization]
timestamp: 2026-12-11T15:19:59+09:00
---

# The problem

Coding agents write code faster than a person can read it. The owner of a
codebase loses the picture of their own system.

The current remedy does not hold. A dated architecture document (for example
`ARCHITECTURE_20260421.md`) is a snapshot: it is false soon after it is written.
A rule in `CLAUDE.md` that tells agents to update it is sometimes missed.

# What archiframe must answer

A graphic view of a codebase that answers four questions:

| # | Question | Meaning |
| --- | --- | --- |
| 1 | What is the architecture now? | A picture that is always true, not a dated file. |
| 2 | What does each part do? | Each part has a short, clear explanation of its job. |
| 3 | What changed? | The owner can see where the agents worked. |
| 4 | What does each part impact? | If a part changes, the owner can see which other parts depend on it. |

# Constraints

- **Design first.** This effort produces a spec. Nothing is built until the
  spec is agreed.
- **Reader.** The owner of the codebase, returning after agents have worked.
- **Generic.** Not built for one project. It must work on any repository.
- **Rust first, other languages later.** The owner builds mainly in Rust. The
  design must allow other languages to be added later.
- **Open source.** Public from the start, so that other people can contribute.
- **Always current on the protected branches.** On `development` and `main`,
  when everything is committed, the archiframe view agrees with the code.
- **No dependence on agent memory.** Freshness must not rely on an agent that
  remembers a rule.
- **Graphic.** A visual view, not only text.

# Inspirations, not requirements

These showed the owner that a graphic view helps. None of them is a required
part of archiframe. The spec may use them, replace them, or ignore them.

- **PR Lens** — animated architecture and data-flow diagrams, with a
  "blast radius" view of a change.
- **`/engineering:architecture`** — an agent skill that writes an
  `ARCHITECTURE.md` in prose.
- **Mermaid** — diagrams written as text inside markdown.

# The codebases it must handle in time

The owner's repositories give the range of shapes archiframe will meet:

- Rust: Axum servers, Cloudflare Workers (WebAssembly) with D1, Tauri desktop
  apps, CLI crates in a Cargo workspace.
- TypeScript: Next.js apps, Cloudflare Workers and Pages.
- Go: command-line tools, often beside a main app in another language.
- Ruby on Rails and Python: older or smaller projects.

Many repositories mix languages, for example a Rust core with a React UI, or a
Rust Worker with a Go CLI.

The owner's apps expose several interfaces to the same logic: **MCP, UTCP,
REST and CLI**. "What does each part do" must include these entry points.

# Owner's direction (context, out of scope)

The owner is moving towards agent-to-agent products: a user asks a language
model, and the model reaches the app through an interface (MCP, UTCP, REST,
CLI) instead of the user navigating a website. This is not part of archiframe.
It is recorded because it explains why agent-facing interfaces matter in the
owner's architectures.

# Related

- [Decisions](/decisions.md)
- [Open questions](/open-questions.md)
- [Prior art](/prior-art.md)
