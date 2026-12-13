---
type: Ticket
title: "What form does the tool take?"
description: "What does a developer install and run: a command-line tool, an agent skill, or both?"
x-wayfinder-type: grilling
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["05"]
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-12T09:54:28+09:00" }
verified: { by: "human:adusingi", at: "2026-12-13T10:29:16+09:00" }
---

## Question

What does a developer install and run: a command-line tool, an agent skill, or both?

It must work with no manual setup for each repository. Decide the form, the language it is written in, and the first commands. The owner asked the lead agent, as CTO, to advise whether a framework, a skill, or both is the best solution.

## Notes

Recorded 2026-12-12, from
[ticket 09](/wayfinder/tickets/09-who-writes-what-each-part-does.md).

- **The language model writes into the code, not into the map** (D54). When
  a description is missing or old, an agent writes or corrects the doc
  comment through a normal commit. Decide if ikarita ships a skill that
  does this work, and if it is in v0.
- **The name of the product can change** (D30). The command name and the
  folder that the tool writes into a repository are the places where the
  name matters. Keep the name in one place.

## Answer

Resolved 2026-12-12. The owner decided, on the advice of the lead agent as
CTO.

**The form: one command-line tool and one small skill (D55).** The tool is
the product. It reads the code, writes the map, checks that the map is
current, and opens the interactive view. It uses no language model, so the
same commit always gives the same result. The skill has no logic of its own.
It tells an agent how to use the tool.

```text
┌─────────────────────────────────────────┐   ┌───────────────────────────────┐
│ The tool (one binary)                   │   │ The skill (one text file)     │
│ • reads the code                        │◄──│ • tells an agent to read the  │
│ • writes the map                        │   │   map before it changes code  │
│ • checks that the map is current        │   │ • tells an agent to write a   │
│ • opens the interactive view            │   │   missing doc comment         │
│ No language model.                      │   │ No logic. It runs the tool.   │
└─────────────────────────────────────────┘   └───────────────────────────────┘
```

| # | Decision |
| --- | --- |
| D55 | v0 ships **one command-line tool and one small skill**. All exact work is in the tool. This sharpens D20. |
| D56 | The tool is written in **Rust**. It gets the exact facts of a Go repository from the `go` command. |
| D57 | The first commands are **`map`**, **`check`** and **`open`**. There is no configuration file. Each command can print JSON. There is no MCP server in v0. |
| D58 | In v0 the skill does **two jobs**: it tells an agent to read the map before it changes code, and to write a doc comment where the map says "no description in the code". |
| D59 | The tool is **one binary with no runtime**. It needs the `cargo` command for a Rust repository and the `go` command for a Go repository. When one is missing, it stops with a clear message and writes no partial map. It never builds the code and never uses the network. |
| D60 | **The binary contains the skill text.** The command `skill` installs it for the developer, one time, not for each repository. |
| D61 | `open` writes the interactive view as **one page that contains everything** and opens it in the browser. There is no server process and no account. |

**The commands of v0:**

| Command | What it does |
| --- | --- |
| `map` | Reads the repository and writes the map: the markdown and the data. |
| `check` | Fails when the committed map is not the map that the code gives. A hook or a CI job runs it. Ticket 10 decides if the map is committed, so ticket 10 can change this command. |
| `open` | Writes the interactive view as one page and opens it in the browser. |
| `skill` | Installs the skill for the developer. |

The tool finds `Cargo.toml`, `go.mod` and the Wrangler files itself, and it
obeys `.gitignore` (D18).

**Reasons:**

- **A skill alone cannot keep the map current.** A skill runs only when an
  agent decides to run it. That is the weakness that D10 forbids. A git hook
  or a CI job can run a binary, but it cannot run a skill.
- **A tool alone leaves one job with no owner.** D54 says that an agent
  writes the missing doc comments. An agent needs instructions for that
  work, and a skill is the correct form for instructions. In the owner's
  repositories, between 59% and 100% of the Rust modules have a description,
  so some repositories need this work.
- **Rust.** The best parser for Rust code is a Rust library, and the module
  tree of a crate is the hardest thing to read correctly in v0. Go loses
  nothing: `go list` gives the exact facts. The later, costly layer for Rust
  is also a Rust library (D25). The owner's hosted services are Rust on
  Cloudflare Workers, so a later service can use the same code for the
  model of the map. The cost: Rust is harder for an outside contributor
  than Go.
- **No partial map.** A partial map is different from the full map of the
  same commit, and then `check` fails for no good reason.
- **Fast and safe.** Measured on one repository of the owner with four
  crates and one Go module: `cargo metadata --no-deps` takes 0.07 s, and
  `go list` takes 0.09 s with the network forbidden. A run at each commit
  is possible.
- **The skill inside the binary.** The skill and the tool always have the
  same version. The skill cannot describe a command that the installed tool
  does not have. The skill uses the open `SKILL.md` format.
- **One page.** There is no port and no process to stop. The page works
  with no network. The same page is the thing to put behind a link in
  ticket 15. The cost: the page does not refresh when the code changes; the
  developer runs `open` again.

**The other forms that were compared:**

| Form | Result |
| --- | --- |
| A framework of rules that agents obey in each repository | No. An agent can miss a rule (D10). |
| A framework as a library that others build on | It is inside the tool: the boundary for a new language (ticket 13). It is not a second thing to install. |
| An MCP server | Later. A thin layer on the same binary. |
| A CI job or a git hook | The same binary, run by a machine. Ticket 10 decides. |
| A hosted service | It does not make the map. Ticket 15 decides if sharing needs one. |
| An editor extension | Later. The browser page works with all editors. |
| A desktop app | No. The browser page is sufficient. |
| A mode of `open` that refreshes the page when the code changes | Later. |

**The name (D30).** The name of the product appears in two places only: the name of
the command, and the folder that the tool writes into a repository. The code
defines the name in one place. Ticket 10 decides the folder.

**Consequences for later tickets:**

- [Ticket 10](/wayfinder/tickets/10-how-is-freshness-enforced.md): a hook
  can run `map` and a CI job can run `check`. Ticket 10 decides if the map
  is committed, the folder, and if a command installs the hook.
- [Ticket 12](/wayfinder/tickets/12-which-licence.md): the licence covers
  the binary, the skill text, and the page that `open` writes.
- [Ticket 13](/wayfinder/tickets/13-how-does-a-contributor-add-a-language.md):
  the tool is in Rust, so decide if a contributor adds a language in Rust
  inside the tool, or through a different boundary.
- [Ticket 14](/wayfinder/tickets/14-what-does-the-map-look-like.md): the
  prototype has the form of D61: one page, no server, no network.
- [Ticket 15](/wayfinder/tickets/15-how-is-a-view-shared-with-a-team.md) is
  now unblocked. The thing to share is the one page of D61.

## Blocked by

- [Build or adopt?](/wayfinder/tickets/05-build-or-adopt.md)

## Related

- [Glossary](/glossary.md)
- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
