---
type: Decision Log
title: Decisions confirmed by the owner
description: Each decision the owner has confirmed during the design of archiframe, with the date. A decision is listed only after the owner said yes.
tags: [archiframe, decisions]
timestamp: 2026-12-11T17:01:20+09:00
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

# Notes

- D12 first named PR Lens for the interactive view. D15 removed that
  commitment: the tool behind the interactive view is open.
- D16 replaces an earlier proposal ("personal tool first") that the owner did
  not accept.
- D19 was first recorded as "people who read less and less code". The owner
  chose the simpler form the same day: the reader is a developer in v0, and the
  wider readership is the goal after v0 (D21).
- These are the decisions made while charting. Decisions made after the map
  was created are recorded on their ticket and indexed in the
  [Wayfinder map](/wayfinder/map.md).

# Related

- [Brief](/brief.md)
- [Wayfinder map](/wayfinder/map.md)
