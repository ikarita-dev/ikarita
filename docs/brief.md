---
type: Brief
title: ikarita brief
description: The problem ikarita solves, the four questions it answers, and the constraints the owner has fixed. Confirmed by the owner as correct on 2026-12-11.
x-ikarita-status: confirmed
tags: [ikarita, brief, architecture, visualization]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-20T22:56:54+09:00" }
verified: { by: "human:adusingi", at: "2026-12-13T10:29:16+09:00" }
---

> The name of the product is "ikarita", the Kinyarwanda word for "map" (D62).
> Until 2026-12-12 the working name was "archiframe" (D30).

# The problem

Coding agents write code faster than a person can read it. The owner of a
codebase loses the picture of their own system.

The current remedy does not hold. A dated architecture document (for example
`ARCHITECTURE_20260421.md`) is a snapshot: it is false soon after it is written.
A rule in `CLAUDE.md` that tells agents to update it is sometimes missed.

# What ikarita must answer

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
- **Reader in v0.** A developer who returns to a codebase after agents have
  worked on it.
- **Reader after v0 (the goal).** Keep the depth for the developer, and also
  serve people who work in software and know it well but do not write code
  every day, such as product managers. The regular vibe coder comes later
  still.
- **No manual setup.** ikarita finds the structure of a repository itself.
  Nobody describes the architecture by hand for each repository.
- **A CLI tool.** ikarita is a command-line tool: one binary that reads the
  code and writes the map, with a small skill that tells an agent how to
  use it, and a check in CI. It is not a framework: the code of an app
  does not depend on it, and the app works the same without it (D498).
- **It keeps improving.** ikarita gets better over time as people rely on
  it more and read code less.
- **Generic.** Not built for one project. It must work on any repository.
- **Rust and Go first, other languages later.** The owner builds in Rust and
  Go. The design must allow other languages to be added later.
- **Open source.** Public from the start, so that other people can contribute.
- **Always current on the protected branches.** On `development` and `main`,
  when everything is committed, the ikarita view agrees with the code.
- **No dependence on agent memory.** Freshness must not rely on an agent that
  remembers a rule.
- **Graphic.** A visual view, not only text. The HTML view matters as much
  as the markdown view. The diagram is the centre of ikarita.
- **Linked to the code.** Each part and each relation in a view links to its
  place in the code.
- **Shareable with a team.** A developer can send a web link to a team member,
  and the team member opens the same view in a browser.

# Inspirations, not requirements

These showed the owner that a graphic view helps. None of them is a required
part of ikarita. The spec may use them, replace them, or ignore them.

- **PR Lens** — animated architecture and data-flow diagrams, with a
  "blast radius" view of a change.
- **`/engineering:architecture`** — an agent skill that writes an
  `ARCHITECTURE.md` in prose.
- **Mermaid** — diagrams written as text inside markdown.

# The codebases it must handle in time

The owner's stack, now and in the near future, is the first target:

- **Rust**: Axum servers, Cloudflare Workers (WebAssembly) with D1, Tauri
  desktop apps, CLI crates in a Cargo workspace.
- **Go**: command-line tools and services, often beside a Rust app in the same
  repository.
- **HTML, vanilla JavaScript and plain CSS**: pages built with progressive
  enhancement. Content and forms work with JavaScript off, so a language model
  can read every page.

Not a target for now: Ruby on Rails, Next.js and other TypeScript frameworks,
Python. The owner has older projects in them but does not plan new work there.
A contributor may add them later.

The owner's apps expose several interfaces to the same logic: **MCP, UTCP,
REST and CLI**. "What does each part do" must include these entry points.

# Owner's direction (context, out of scope)

The owner is moving towards agent-to-agent products: a user asks a language
model, and the model reaches the app through an interface (MCP, UTCP, REST,
CLI) instead of the user navigating a website. This is not part of ikarita.
It is recorded because it explains why agent-facing interfaces matter in the
owner's architectures.

# Related

- [Decisions](/decisions.md)
- [Wayfinder map](/wayfinder/map.md)
- [Prior art](/prior-art.md)
