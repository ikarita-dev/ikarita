---
type: Ticket
title: "What is a part on the map?"
description: "What are the things the map shows, what are they called, and how many zoom levels are there?"
x-wayfinder-type: grilling
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["02", "03"]
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-12T09:54:28+09:00" }
verified: { by: "human:adusingi", at: "2026-12-13T10:29:16+09:00" }
---

## Question

What are the things the map shows, what are they called, and how many zoom levels are there?

Candidates: repository, crate or package, module, entry point (MCP, UTCP, REST, CLI), data store, external service, page or template or form. Decide which of these are parts in v0, which words ikarita uses for them in both Rust and Go, and how the reader moves between levels. This fixes the glossary.

## Notes

Recorded 2026-12-11, from the session of
[ticket 05](/wayfinder/tickets/05-build-or-adopt.md).

- **Each part has a kind, and the view shows it.** In v0 the view shows
  a shape for each kind of part (D29). Groups were first in v0 too; D37
  moved them to later. The owner's example
  picture had a person, a browser page, a service, and a database drawn as a
  cylinder, inside named areas such as "Backend" and "Data stores". Decide
  the kinds here. The kind must come from extraction, not from a person.
- **Each part links to its place in the code** (D28). So a part must carry
  the path, and the line where that is known.
- **A database is a part** in the owner's picture of the problem. See the
  notes on [ticket 08](/wayfinder/tickets/08-what-does-impact-mean.md).

## Blocked by

- [What can be extracted from a Rust repository?](/wayfinder/tickets/02-what-can-be-extracted-from-a-rust-repository.md)
- [What can be extracted from a Go repository?](/wayfinder/tickets/03-what-can-be-extracted-from-a-go-repository.md)

## Answer

Resolved 2026-12-11. The owner decided on the recommendation of the lead agent.
The words are in the [Glossary](/glossary.md).

**The map is a tree of parts. A part is one box. The reader opens a part to
see the parts inside it.**

| Decision | What the owner decided | # |
| --- | --- | --- |
| The levels | Level 1 is the repository: it shows Rust crates, Go modules and data stores. Inside a crate are its Rust modules, as deep as the code goes. Inside a Go module are its Go packages: one flat list, each shown by its short path inside the Go module, for example `internal/api`. The end is a module or a package; from there the link goes to the code. | D31 |
| The words | ikarita has two words of its own: **part** and **kind**. Each box shows the word of its language: crate, module, Go module, Go package. | D32 |
| The parts in v0 | Crate, Rust module, Go module, Go package, and each data store in the Wrangler configuration (D1, R2, KV, queue, Durable Object). | D33 |
| Entry points and pages | Not boxes. A REST route, an MCP tool, a CLI command, a Worker handler and a template are listed on the part that owns them, with a badge for each interface type. | D33 |
| The stable name | Each part has a permanent name made from its kind and its path in the code, for example `crate:billing` or `module:billing::web::invoices`. A renamed part shows as one part removed and one part added. | D34 |
| Not parts | Third-party crates and Go modules (the important ones show as a tag on the part); tests, examples, benchmarks and build scripts; environments (one data store is one part, and it lists its environments). | D35 |
| The output | The label of a crate or a Go package says what it produces: a library, a binary, a Worker or a desktop app. | D36 |
| Groups | Not in v0. The owner is not yet sure what a group is. This changes D29. | D37 |

**Reasons:**

- Measured on one real repository of the owner (Rust, Go and a Worker): 4
  crates, and one of them holds 129 files in 30 top-level modules. A map of
  crates alone hides the architecture. The same repository has 77 HTTP
  routes and 43 templates: too many for boxes.
- A fixed number of levels does not fit real code. A tree does, and the
  reader always does the same thing: open a part.
- The reader in v0 is a developer (D19), who knows the words of each
  language. "Part" and "kind" stay neutral in the model, so the labels can
  change for the readers after v0 (D21).
- Every part in v0 is an exact fact from the cheap layer (D25): `cargo
  metadata`, `go list`, a parse of `mod` declarations, the Wrangler file.
- The change view compares two points in time. It needs a name that stays
  the same.
- The output is exact: it comes from the Cargo targets, the Wrangler file
  and `package main`. It gives each kind its shape (D29).

**Consequences for later tickets:**

- A repository with one crate shows one box at level 1. The view must open
  it at the start. Tickets
  [07](/wayfinder/tickets/07-which-views-does-v0-show.md) and
  [14](/wayfinder/tickets/14-what-does-the-map-look-like.md) decide how.
- How the inside of an open part is drawn, without groups, is for
  [ticket 14](/wayfinder/tickets/14-what-does-the-map-look-like.md).
- The box of a Go package shows its short path, not its package name. The
  owner first chose the name only, then changed it the same day. Reason:
  each command in Go is a package with the name `main`, and two packages in
  different folders can have the same name. A path is always unique, it is
  the name a Go developer already uses, and it shows `cmd/` and `internal/`
  with no extra level. Go packages are not inside each other in the
  language, so a flat list is the true picture.
- The stable name contains no product name, so a change of the name
  of the product (D30) does not touch it.
- Relations between parts are for
  [ticket 08](/wayfinder/tickets/08-what-does-impact-mean.md).

## Named as later, not decided

An idea of the parts after v0. The owner asked for it. It is input for the
cut of v0 and v1, not a decision.

| Possible part | How ikarita can find it | Exact? |
| --- | --- | --- |
| Interface as a box ("REST API", "MCP server", "CLI"): one box for each interface type of a part | The entry points that v0 already lists | Yes, for literal patterns |
| Actor in front of an interface ("Browser", "Agent", "Terminal") | From the interface type | A fixed rule |
| Table inside a data store | `CREATE TABLE` in the migration files | Yes |
| External service (a payment service, an email service) | Host names in the code, names of secrets, known libraries | No: a pattern, shown with a mark |
| Page (templates, grouped) | The link from a template struct to its file | Yes |
| Database outside Cloudflare | Database libraries, a migration folder, a Compose file | Partly |
| Deployment unit (a Compose service, an environment, a cron trigger) | Compose and Wrangler files | Yes |
| Group with a name ("Backend", "Billing") | A person or a language model must choose the name | No |
| Go packages as a tree by their folders | The folder path | Yes |

The lead agent's advice on the order: interfaces and actors first, then
tables, then external services, then pages and deployment units. Later
still: functions inside a module (D9), the flow view (D29), parts in other
repositories (D11).

## Related

- [Glossary](/glossary.md)
- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
