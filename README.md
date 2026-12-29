---
type: Readme
title: ikarita
description: "ikarita: the map of your code. A CLI tool that writes an always-current map of the Rust, Go, TypeScript, JavaScript, Ruby, PHP and Python code of one repository into the repository, and checks in CI that the map is current. Alpha."
tags: [ikarita, readme]
---


# ikarita

Maintained by adusingi. AI tools wrote much of the code.

**See how your app works now, what changed, and which addresses (URLs) to check.**

Agents write code faster than a person can read it. ikarita reads the code of a
repository and draws the map of its architecture. "Ikarita" is the Kinyarwanda word
for "map".

[![A part of the map of laravel.io: a request goes to the routes, which run the controllers, which ask the models.](https://raw.githubusercontent.com/ikarita-dev/ikarita/main/share-service/site/img/app-map.webp)](https://ikarita.dev/guide/the-architecture-now)

*A part of the map of [laravel.io](https://github.com/laravelio/laravel.io), a public
Laravel app. [Open an example in your browser](https://ikarita.dev).*

The map answers four questions:

- [What is the architecture now?](https://ikarita.dev/guide/the-architecture-now)
- [What does each part do?](https://ikarita.dev/guide/what-each-part-does)
- [What changed, and why?](https://ikarita.dev/guide/see-a-change)
- [What does a change impact?](https://ikarita.dev/guide/what-a-change-impacts)

**ikarita itself uses no LLM. It reads your code and draws the map.** Your code stays on
your computer: ikarita sends a map only when you share a link.

This is an **alpha**. The commands and the format of the map can still change before
`0.1.0`.

## Install

ikarita runs on macOS and Linux, on arm64 and x86-64. Windows is not
supported yet.

### With your agent

Paste this line into Claude Code, Codex or another coding agent, in your
repository:

```text
Read https://ikarita.dev/setup.md and follow it.
```

The agent shows you a list and stops. Nothing is installed or changed until you
say yes. Then it installs ikarita and opens your map. No `sudo`, no password, and
no change in your code.
[See an example of the list](https://ikarita.dev/docs/agents#list).

### In your terminal

On macOS and Linux, with no Rust:

```sh
curl -fsSL https://ikarita.dev/install.sh | sh
```

With Rust, `cargo install` builds ikarita in one to two minutes. It needs
Rust 1.89 or later and a C compiler:

```sh
cargo install ikarita --locked --version 0.1.0-alpha.57
```

With [cargo-binstall](https://github.com/cargo-bins/cargo-binstall#installation),
an extra tool of cargo, there is no build:

```sh
cargo binstall ikarita@0.1.0-alpha.57
```

ikarita needs git 2.31 or later. Go code also uses `go` when you have it. Rust,
TypeScript, JavaScript, Ruby, PHP and Python need nothing more.
[Binaries and checksums](https://ikarita.dev/docs/install).
[Update and remove](https://ikarita.dev/docs/update-and-remove).

## Your map

Ask your agent:

```text
Open the ikarita map of this repository.
```

Or in your terminal, in your repository:

```sh
ikarita open
```

Your browser opens the map. It changes no file. Read it from the left to the right,
and click a box to see what it does, what it uses and what uses it.

## Understand one change

Ask your agent:

```text
What did the last 20 commits change, and which URLs must I check? Show me the map.
```

Or in your terminal:

```sh
ikarita open view=change --since HEAD~20
```

In an open map, click **Change**, then click a change. Its card says why the code
changed, which addresses to check, and which files changed. The list is there
when you or your agent open the map, not in a shared map or a map in a file.

## Keep the map in your repository

```sh
ikarita map
```

This writes `docs/ikarita/`, one page for each part, for your team and your agents. Git
hooks keep it current, and a CI job checks it. It also adds a short block to `AGENTS.md`.
[What the first map writes](https://ikarita.dev/docs/first-map#map).

## What works for your framework

| Framework | Path of a request | URLs to check | Follow one URL |
| --- | --- | --- | --- |
| CakePHP, Laravel | yes | yes | yes |
| Ruby on Rails | yes | yes | not yet |
| Next.js | yes | yes | yes |
| Rust: Axum | yes | yes | yes |
| Go: net/http, chi, Gin, Echo, gorilla/mux | yes | yes | not yet |
| Python: FastAPI | yes | yes | yes |
| Another framework | no | no | no |

With another framework, for example Django, Express or Nuxt, you get the folders, the
services, the databases, and the reason of each change. You do not get the URLs.
ikarita reads Rust, Go, TypeScript, JavaScript, Ruby, PHP and Python.
[All that each framework has](https://ikarita.dev/docs/frameworks).

## Main limits

- The map shows only what it looks for. Two parts with no line between them can still
  be related.
- An address that the code makes when it runs has no line. A queue, an event or a
  relation of another model can hide an address to check.
- In Laravel, the PHP code of a Livewire component inside a Blade file is not read, so an
  address to check can be missing.
- ikarita writes no description by itself. A person or an agent writes them.
- A shared link holds a map of one moment, and it stops after at most 90 days.

[All the limits](https://ikarita.dev/docs/limits), for each language.

## New since `0.1.0-alpha.55`

**Your routes or tables are not on the map?** [One page](https://ikarita.dev/docs/not-on-the-map) has six steps to find
out why. The first page of the map also says it for more cases, for example a table that no `CREATE TABLE` makes.

**The list of what is missing is about your own app.** Before, each map had the same lines, also when they were wrong for
it.

**The site works on a phone.** The bar has a button `Menu` with each link: the map, share, the examples and GitHub too.

**The picture shows faster:** 250 ms and not 280 ms, on a slow computer.

**The map of a pull request comment is clearer.** It says that it counts boxes, and it names the branch:
`Boxes in this picture, compared with main (d92992e).`

[All details](https://github.com/ikarita-dev/ikarita/blob/main/CHANGELOG.md).

**When you update,** `ikarita check` fails until you run `ikarita map`, or commit, one
time. Commit `docs/ikarita/`, `AGENTS.md` and the CI job file together. Then each person
of the team needs `0.1.0-alpha.57`. Your descriptions stay.
[All about an update](https://ikarita.dev/docs/update-and-remove#update).

The versions before are in
[CHANGELOG.md](https://github.com/ikarita-dev/ikarita/blob/main/CHANGELOG.md).

## Read more

- [The guide](https://ikarita.dev/guide/): start in five minutes.
- [Share with your team](https://ikarita.dev/guide/share-with-your-team) and
  [use it with your agent](https://ikarita.dev/guide/use-it-with-your-agent).
- [The docs](https://ikarita.dev/docs/): one page for each question.
- [Commands](https://ikarita.dev/docs/commands), and
  [llms.txt](https://ikarita.dev/llms.txt) for an agent.
- [How it works](https://ikarita.dev/docs/how-it-works), and
  [the spec](https://github.com/ikarita-dev/ikarita/tree/main/docs/spec).
- [Host your own share service](https://ikarita.dev/docs/your-own-service#host).

**Did something stop you?**
[Tell us](https://github.com/ikarita-dev/ikarita/issues/new?template=what-stopped-you.yml).
To build ikarita or to change it, read
[CONTRIBUTING.md](https://github.com/ikarita-dev/ikarita/blob/main/CONTRIBUTING.md).
To report a vulnerability, do not open a public issue: follow
[SECURITY.md](https://github.com/ikarita-dev/ikarita/blob/main/SECURITY.md).

## Licence

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

The map that ikarita makes of your repository belongs to you. The licence of
ikarita does not apply to it.

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms or
conditions.
