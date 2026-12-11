---
type: Decision Log
title: Decisions confirmed by the owner
description: Each decision the owner has confirmed during the design of archiframe, with the date. A decision is listed only after the owner said yes.
tags: [archiframe, decisions]
timestamp: 2026-12-11T22:27:25+09:00
---

# Confirmed decisions

| # | Date | Decision |
| --- | --- | --- |
| D1 | 2026-12-11 | The destination of this effort is a **spec** for archiframe. Building comes after. |
| D2 | 2026-12-11 | The first reader is the **owner** of the codebase. |
| D3 | 2026-12-11 | The priority is a **clear view of the current architecture**, always up to date. |
| D4 | 2026-12-11 | archiframe is **generic**. It is not built for one project. |
| D5 | 2026-12-11 | **Rust first**, with a design that lets other languages be added later. |
| D6 | 2026-12-11 | The design record lives as **local markdown** in this repository, in OKF. |
| D7 | 2026-12-11 | The **change view is in scope**: the owner wants to know where a change happened. |
| D8 | 2026-12-11 | The default comparison point for "what changed" is **the last time the owner looked**, built on the ability to compare against any point. |
| D9 | 2026-12-11 | "Where" is shown at the **module / crate level** first. Function level is later. |
| D10 | 2026-12-11 | **No update depends on agent memory.** Extracted facts update automatically on commit; a language-model explanation layer may run on demand. |
| D11 | 2026-12-11 | One view covers **one repository** (for example a Cargo workspace). Views across repositories are later. |
| D12 | 2026-12-11 | Two viewing places: **markdown with diagrams in the repository**, and an **interactive view**. |
| D13 | 2026-12-11 | On **`development` and `main`**, when everything is committed, the archiframe view is up to date. |
| D14 | 2026-12-11 | The view must also show **impact**: what each part affects. |
| D15 | 2026-12-11 | PR Lens, `/engineering:architecture` and Mermaid are **inspirations, not requirements**. |
| D16 | 2026-12-11 | archiframe is **open source from the start**. |
| D17 | 2026-12-11 | The first two languages are **Rust and Go**. Rails, Next.js and other stacks are not a target for now. This sharpens D5. |
| D18 | 2026-12-11 | **No manual setup for each repository.** The tool finds the structure itself. |
| D19 | 2026-12-11 | In **v0** the reader is **a developer**. This keeps D2 simple. |
| D20 | 2026-12-11 | archiframe is a framework or skill that **keeps improving** over time. |
| D21 | 2026-12-11 | **After v0, the goal** is to keep the depth for the developer and also serve people who work in software but do not write code daily, such as product managers. The regular vibe coder comes later still. |
| D22 | 2026-12-11 | The interactive view is **shareable with a team by a web link**. The owner can host it under `mobayilo.com` or under a new domain. |
| D23 | 2026-12-11 | In v0, sharing is a **read-only link**: the team member sees the same view at the same part. Comments and live collaboration come later. |
| D24 | 2026-12-11 | archiframe is built as a **new core**. It is not a fork of an existing tool, and it does not run an existing tool as its engine. |
| D25 | 2026-12-11 | v0 stands only on the **cheap and exact extraction layer**: `cargo metadata`, `go list`, a parse of the source, and the Wrangler configuration. The costly layer (rust-analyzer, rustdoc JSON, call graphs) is not in v0; the design keeps a place for it later. |
| D26 | 2026-12-11 | archiframe **draws its own views**. It does not produce a model for another viewer. The markdown view uses Mermaid, because GitHub draws only Mermaid. |
| D27 | 2026-12-11 | archiframe has **its own model** of parts and relations. Export to other tools is later than v0. |
| D28 | 2026-12-11 | In v0, each part and each relation in a view **links to its place in the code**. |
| D29 | 2026-12-11 | The **flow view** (numbered steps of one request through the parts) is a goal **after v0**. v0 shows the structure, with groups and a shape for each kind of part. (D37 moved groups to later.) |
| D30 | 2026-12-11 | **"archiframe" is a working name.** The owner may replace it with a name that is easier to understand. The design does not put the name into things that are hard to change. |
| D31 | 2026-12-11 | The map is a **tree of parts**. Level 1 shows crates, Go modules and data stores. Inside a crate are its Rust modules, as deep as the code goes. Inside a Go module are its Go packages, as one flat list; each box shows the short path inside the Go module, for example `internal/api`. The reader opens a part to see the parts inside it. |
| D32 | 2026-12-11 | archiframe has two words of its own, **part** and **kind**. Each box shows the word of its language: crate, module, Go module, Go package. |
| D33 | 2026-12-11 | **Parts in v0**: crate, Rust module, Go module, Go package, and each data store in the Wrangler configuration. Entry points and pages are **not boxes**: they are lists on the part that owns them, with a badge for each interface type. External services are later. |
| D34 | 2026-12-11 | Each part has a **stable name** made from its kind and its path in the code. In v0 a renamed part shows as one part removed and one part added. |
| D35 | 2026-12-11 | **Not parts**: third-party crates and Go modules (the important ones are a tag on the part), tests, examples, benchmarks, build scripts, and environments. |
| D36 | 2026-12-11 | The label of a crate or a Go package says its **output**: a library, a binary, a Worker or a desktop app. |
| D37 | 2026-12-11 | **Groups are not in v0.** What a group is, is decided later. This changes D29. |

# Notes

- D12 first named PR Lens for the interactive view. D15 removed that
  commitment: the tool behind the interactive view is open.
- D16 replaces an earlier proposal ("personal tool first") that the owner did
  not accept.
- D19 was first recorded as "people who read less and less code". The owner
  chose the simpler form the same day: the reader is a developer in v0, and the
  wider readership is the goal after v0 (D21).
- D1–D23 are the decisions made while charting. From D24, each decision comes
  from a resolved ticket. The reasons are on the ticket, and the
  [Wayfinder map](/wayfinder/map.md) indexes the tickets.
- D24–D29 come from
  [Build or adopt?](/wayfinder/tickets/05-build-or-adopt.md).
- D30 is a remark of the owner during the session of
  [What is a part on the map?](/wayfinder/tickets/06-what-is-a-part-on-the-map.md).
  D31–D37 come from that ticket. The words are in the
  [Glossary](/glossary.md).
- D31 first said that a Go package shows its name only. The owner changed
  it the same day to the short path, because each command in Go is a
  package with the name `main`.
- D37 changes D29: the owner said that the idea of a group is not yet clear,
  and that it can confuse in v0.
- D28 and D29 follow an example picture from the owner: a sequence view in
  the style of LikeC4. It is an example of the result, not a requirement to
  use a tool (see D15).

# Related

- [Brief](/brief.md)
- [Wayfinder map](/wayfinder/map.md)
- [Glossary](/glossary.md)
