---
type: Spec
title: "ikarita v0 spec — the overview"
description: "Says what ikarita is, what v0 contains and what it does not contain, the rules that apply to each part of the spec, and how to read the spec: the files in reading order and the words must and can."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-30T04:53:35+09:00" }
---

This is the first file of the spec of ikarita v0. A builder reads it
first. It says what ikarita is, what v0 contains, the rules that apply
everywhere, and how to read the other files. The words of the spec are in
[The words](/spec/01b-words.md).

The spec is the one source for a builder. Each rule and each value is in
the spec itself. The design record (the brief, the decisions, the
tickets, the prototype) is not needed to build.

# What ikarita is

Coding agents write code faster than a person can read it. The owner of
a codebase loses the picture of their own system. A dated architecture
document is false soon after it is written, and a rule that tells agents
to update it is sometimes missed.

ikarita draws the architecture of one Rust or Go repository as a map that
is always current. The map answers four questions:

1. What is the architecture now?
2. What does each part do?
3. What changed?
4. What does each part use, and what uses it?

The map comes from the code, with no manual setup (D18). On the
protected branches, when everything is committed, the map agrees with the
code (D13). Freshness never depends on the memory of an agent (D10).

In v0 the reader is a developer who returns to a codebase after agents
have worked on it (D19). After v0, the goal is to keep this depth and also
serve people who know software well but do not write code every day, such
as product managers (D21).

# What v0 contains

- **One tool**, the command `ikarita`, written in Rust (D55, D56, D62),
  with the commands `map`, `check`, `open`, `skill`, `share` and
  `unshare`, and `hook`, which only the git hooks call (D57, D60, D82,
  D85). Each command can print JSON (D57).
- **Three readers**: Rust, Go and Wrangler (D74). The parts: crate, Rust
  module, Go module, Go package, and each data store of a Wrangler file
  (D33): D1 database, R2 bucket, KV namespace, queue, Durable Object.
- **Entry points and pages** on the part that owns them, with an
  interface type: REST, MCP, UTCP, CLI, Worker or Desktop (D33, D111).
  Nine patterns find them: Axum routes, Worker handlers, rmcp tools, clap
  derive commands, Tauri commands, Askama templates as pages, `net/http`
  and chi routes, cobra commands (D106).
- **One relation, "uses"**, exact or approximate, from a Cargo
  dependency, a Go import, a `use` line or a path in Rust code, or a
  binding name (D45, D48). The map says what it did not look for (D46).
- **The committed map**: markdown pages in `docs/ikarita/`, one for each
  part, with small Mermaid pictures (D66, D71, D100, D110).
- **Freshness**: git hooks that make the map at each commit and local
  merge (D67), the guard `ikarita check` in CI (D68), and a setup with no
  step to remember (D70). The CI job file and the versions of a map are
  in [Freshness: the CI job](/spec/11c-freshness-ci.md).
- **The interactive page**: one HTML file with the structure view, the
  change view and the impact view, the tree, the path and the card
  (D38, D61, D91, D94).
- **The change view** against the last time the developer looked, or
  any commit, and the age of each description (D8, D53).
- **Sharing**: the page as a file, or a shared link through the share
  service, which stores only locked data (D82, D83, D86).
- **One small skill** inside the binary, which tells an agent how to use
  the tool (D55, D58, D60).

# What v0 does not contain

These come after v0. A builder must not build them, and must not close
their doors. [After v0](/spec/17-after-v0.md) lists each one with its
door.

- The flow view, the data view, the deployment view, and groups (D29,
  D37, D39).
- The function level; external services and databases outside
  Cloudflare as parts (D9, D33).
- Calls over the network, SQL tables and calls through a trait as
  relations (D45); the costly extraction layer (D25).
- Text from a language model in the map (D54).
- An MCP server (D57); an editor extension; an `open` that refreshes.
- The private link (D90); comments (D23); a live link to a branch.
- Windows and Homebrew (D108); a search in the tree, a layout for a
  narrow window, the font file inside the page, a hook after a rebase,
  and a CI job file for hosts other than GitHub (D107).

# The rules that apply everywhere

Each spec file obeys these rules. A rule in a later file never weakens
one of them.

- **One binary, no runtime.** The tool is one binary. It needs
  `git` (D56). It reads a Rust repository from its files, with no `cargo`
  and no Rust on the computer (D986). For a Go repository
  it uses the `go` command, and reads the files alone when `go` is missing
  or too old (D858).
- **No configuration file.** The tool finds the structure itself (D18,
  D57). A command never asks a question.
- **No language model in the tool.** The tool does all exact work. No
  text from a language model goes directly into the map (D54, D55).
- **No build and no network.** The tool never builds the code. Only
  `share`, `unshare` and `comment --link` use the network (D59, D84, D1122).
- **No partial map.** When the tool cannot make the whole map, it writes
  no map and says why (D59).
- **The same code gives the same map, byte for byte**, on each computer
  and at each run (D69, D72).
- **The committed map depends only on the code** of its commit: no date,
  no commit, no name of the repository, no "last looked" marker (D69).
- **The tool owns `docs/ikarita/`.** Nobody edits a file there by hand
  (D71, D72).
- **The hook never stops a commit.** When it cannot make the map, it
  prints one line and the commit passes (D73).
- **A reader gives facts only.** It never draws, writes a file, reads git
  or decides how the map looks; the core does that (D76).
- **The licence.** All things in the repository of ikarita have the
  licence `MIT OR Apache-2.0` (D63). The map of a repository belongs to
  the owner of that repository (D64). A contributor gives their work
  under the same licence (D65).
- **macOS and Linux** (D108), each on x86-64 and arm64.
- **The name in one place.** The code defines the name "ikarita" one time
  (D30, D62); [The repository of ikarita](/spec/16a-repository.md) lists
  each place that takes it from there.
- **At most 350 lines in a file of the code**, up to 600 only when that is
  clearly the best for the code (D119).

# How to read the spec

- **"Must"** and **"must not"** give a rule. **"Can"** gives an ability.
  The spec does not use "should" or "may" for a rule.
- A rule that comes from a decision of the owner ends with its number,
  for example (D45). A rule with no number is a rule of the spec.
- Each file starts with what it specifies and what it does not, and ends
  with "Decisions covered" and "Related".
- When a rule belongs to a different file, the file links to it and does
  not repeat it. The file that owns a rule wins.
- The examples use only the made-up repositories `example-shop` and
  `example-fleet`, and the smaller examples of `03d`.
- In each limit of the spec, 1 KB is 1000 bytes. 1 KiB is 1024 bytes and
  1 MiB is 1048576 bytes.
- [The build order](/spec/16c-build-order.md) says, for each step, which
  files a builder of that step needs.

# The files in reading order

| File | Subject | What it specifies |
| --- | --- | --- |
| [01a](/spec/01a-overview.md) | Overview | What ikarita is, v0, the rules of all files, the reading order |
| [01b](/spec/01b-words.md) | Words | Each word of the spec and the words to avoid |
| [02a](/spec/02a-parts.md) | Model | The tree of parts, kinds, labels, outputs, tags, places, the facts of a data store, sameness |
| [02b](/spec/02b-part-content.md) | Model | Entry points and pages, descriptions, "uses", what the map did not look for, the files of a part |
| [02c](/spec/02c-map-data.md) | Model | The JSON format of the map data, byte by byte |
| [02d](/spec/02d-stable-names.md) | Model | The stable name of each part |
| [02e](/spec/02e-map-data-example.md) | Model | One complete example of the map data, byte for byte |
| [03a](/spec/03a-reader-boundary.md) | Readers | The reader boundary, its errors, the outside commands |
| [03b](/spec/03b-example-repositories.md) | Readers | How to add a reader; the example repositories and their test |
| [03c](/spec/03c-patterns.md) | Readers | The boundary of a pattern and the patterns of v0 |
| [03d](/spec/03d-small-examples.md) | Readers | The smaller example repositories |
| [03e](/spec/03e-command-runner.md) | Readers | How the core runs `go` |
| [03f](/spec/03f-example-shop.md) | Readers | The example repository `example-shop` and `example-shop-before` |
| [03g](/spec/03g-reader-rules.md) | Readers | The rules that each reader obeys |
| [04a](/spec/04a-rust-reader.md) | Rust reader | Files, manifests, crates, outputs, tags |
| [04b](/spec/04b-rust-modules.md) | Rust reader | The module tree, descriptions, files |
| [04c](/spec/04c-rust-relations.md) | Rust reader | Relations |
| [04d](/spec/04d-rust-patterns.md) | Rust reader | The six patterns; what it did not look for |
| [05a](/spec/05a-go-reader.md) | Go reader | Files, `go list`, Go modules and Go packages |
| [05b](/spec/05b-go-content.md) | Go reader | Descriptions, relations, tags |
| [05c](/spec/05c-go-patterns.md) | Go reader | The three patterns; what it did not look for |
| [06a](/spec/06a-wrangler-reader.md) | Wrangler reader | Files, the parse, the keys, errors |
| [06b](/spec/06b-wrangler-stores.md) | Wrangler reader | Which entries are one data store, its name and facts |
| [07a](/spec/07a-core-map.md) | Core | From the facts to the map data |
| [07b](/spec/07b-core-levels.md) | Core | Levels, lines, home, neighbours |
| [07c](/spec/07c-core-change.md) | Core | The change, "may be affected", "description not updated" |
| [07d](/spec/07d-core-impact.md) | Core | The impact of a selected part |
| [07e](/spec/07e-core-join.md) | Core | The join of a binding name to its data stores |
| [07f](/spec/07f-core-change-tests.md) | Core | The tests of the change |
| [08a](/spec/08a-places-rows.md) | Places | Boxes, rows, the frame |
| [08b](/spec/08b-places-lines.md) | Places | The routes of the lines, the tests of the places |
| [09a](/spec/09a-committed-map.md) | Committed map | The folder, the safety rule, file names, the header |
| [09b](/spec/09b-committed-map-pictures.md) | Committed map | Words, Mermaid pictures and their limit, rows, bytes |
| [09c](/spec/09c-committed-map-pages.md) | Committed map | Links, text from the code, each line of a page |
| [09d](/spec/09d-committed-map-examples.md) | Committed map | The README and a page of `example-shop`, byte for byte |
| [09e](/spec/09e-committed-map-tests.md) | Committed map | Two more pages, and the tests |
| [10a](/spec/10a-commands.md) | Commands | The rules of each command, exit codes, JSON, the position text |
| [10b](/spec/10b-commands-map-check.md) | Commands | `map` and `check` |
| [10c](/spec/10c-commands-open-skill.md) | Commands | `open` and `skill`; `share`, `unshare` and `hook` |
| [10d](/spec/10d-commands-output.md) | Commands | The JSON results and all messages |
| [10e](/spec/10e-commands-tests.md) | Commands | The tests of the commands and of the skill |
| [11a](/spec/11a-freshness-hooks.md) | Freshness | The hooks, the git events, the replacement of a commit |
| [11b](/spec/11b-freshness-setup.md) | Freshness | Hook scripts, the check of the hooks, the setup |
| [11c](/spec/11c-freshness-ci.md) | Freshness | The CI job file, the versions, the tests of freshness |
| [11d](/spec/11d-freshness-merges.md) | Freshness | Merges, the one conflict, the repair |
| [11e](/spec/11e-freshness-replace.md) | Freshness | The replacement of a commit: identities, signature, undo |
| [12a](/spec/12a-interactive-page.md) | Interactive page | The file, its data, its areas and controls |
| [12b](/spec/12b-page-map.md) | Interactive page | The drawing of a level |
| [12c](/spec/12c-page-views.md) | Interactive page | The three views and the marks |
| [12d](/spec/12d-page-tree-path.md) | Interactive page | The tree and the path |
| [12e](/spec/12e-page-card.md) | Interactive page | The card |
| [12f](/spec/12f-page-position-keys.md) | Interactive page | The position, home, the keys, accessibility |
| [12g](/spec/12g-page-grounds-tests.md) | Interactive page | The grounds, the look, size and speed, the tests |
| [13a](/spec/13a-compared-point.md) | Change view | Now, the looks, the compared point, the map of a commit |
| [13b](/spec/13b-description-age.md) | Change view | The age of a description |
| [14a](/spec/14a-sharing.md) | Sharing | The two ways, the snapshot, the link |
| [14b](/spec/14b-share-service.md) | Sharing | The share service |
| [14c](/spec/14c-share-commands.md) | Sharing | `share`, `unshare`, the local record |
| [14d](/spec/14d-share-lock.md) | Sharing | The lock, byte for byte |
| [14e](/spec/14e-shared-page.md) | Sharing | The shared page, its safety, the pages of the service |
| [14f](/spec/14f-share-service-safety.md) | Sharing | The safety of the service, own hosting |
| [15](/spec/15-skill.md) | Skill | The skill text and its installation |
| [16a](/spec/16a-repository.md) | Repository | The crates, the folders, the name, the rules of the code |
| [16b](/spec/16b-tests-release.md) | Repository | The tests, the CI, the release |
| [16c](/spec/16c-build-order.md) | Repository | The build order |
| [16d](/spec/16d-libraries.md) | Repository | The libraries, the allowed licences, `deny.toml` |
| [17](/spec/17-after-v0.md) | After v0 | Each later thing and its door |
| [18](/spec/18-coverage.md) | Coverage | D1–D122, each with the file that covers it (`18-coverage.md`) |
| [19a](/spec/19a-js-reader.md) | TypeScript and JavaScript reader (`0.1.0-alpha.5`) | Files, Apps, words, parser, limits |
| [19b](/spec/19b-js-inside.md) | TypeScript and JavaScript reader | Folders and files, what is left out, descriptions |
| [19c](/spec/19c-js-imports.md) | TypeScript and JavaScript reader | The imports |
| [19d](/spec/19d-served-website.md) | TypeScript and JavaScript reader | The website that a Worker serves; the needs |
| [19e](/spec/19e-js-examples.md) | TypeScript and JavaScript reader | The example repositories |
| [20a](/spec/20a-folder-map.md) | The folder map (`0.1.0-alpha.6`) | Which folders are boxes, their pictures, lines, marks, names and positions; the data |
| [20b](/spec/20b-folder-pictures.md) | The folder map | The path row, the head, the lines and their tests, the folder box, its card, the tree, the legend |
| [21a](/spec/21a-services-databases.md) | Services, databases and jobs (`0.1.0-alpha.7`) | The package and variable facts of the readers, the catalog join, the service and database parts |
| [21b](/spec/21b-catalog.md) | Services, databases and jobs | The catalog of known packages: file, format, match, review, first rows |
| [21c](/spec/21c-jobs.md) | Services, databases and jobs | The jobs of Wrangler and `vercel.json`, and the part that runs a job |
| [21d](/spec/21d-services-view.md) | Services, databases and jobs | The card, the pictures, the committed pages, the data versions, the size, the speed, what waits |
| [22a](/spec/22a-addresses.md) | Addresses and pages (`0.1.0-alpha.8`) | The addresses of the code, the request rule, the own hosts, the address join, the web address part |
| [22b](/spec/22b-hosts.md) | Addresses and pages | The hosts of the catalog: file, format, match, review, first rows |
| [22c](/spec/22c-website-api-pages.md) | Addresses and pages | The pages and routes of Next.js, Astro and SvelteKit; the line from a website to its API |
| [22d](/spec/22d-addresses-view.md) | Addresses and pages | The card, the pictures, the committed pages, the data versions, the size, the speed, what waits |
| [23a](/spec/23a-description-templates.md) | Description templates (`0.1.0-alpha.10`; mostly removed by D590) | `ikarita.toml`, `ikarita template`, the template view, the proposed part, the words before and after a template, the file comment after the imports |
| [23b](/spec/23b-local-server.md) | Description templates | The local server of `open`, its safety, Share through it, the size, the tests |
| [23c](/spec/23c-open-for-an-agent.md) | The local server | `open` with no terminal: the server that continues after the command, when it stops, the page in a file when there is no server, what the page says when the server stopped, and the tests |
| [24a](/spec/24a-rust-gaps.md) | Rust gaps (`0.1.0-alpha.11`) | The Wrangler file of a Worker by its `main`, binding names in constants, the routes of `worker::Router`, the binary of a crate with a library |
| [25a](/spec/25a-component-files.md) | Component files (`0.1.0-alpha.12`) | The block scanner of `.vue`, `.svelte` and `.astro` files, the part, the imports, the aliases of frameworks, the description |
| [25b](/spec/25b-component-pages.md) | Component files | The words Vue app and Svelte app, the Nuxt pages, what stays out, the data, the examples, the tests, the speed |
| [27a](/spec/27a-ruby-reader.md) | Ruby reader | the Ruby reader: files, Apps, words, parser and limits |
| [27b](/spec/27b-ruby-inside.md) | Ruby reader | the Ruby reader: the parts inside an App and their descriptions |
| [27c](/spec/27c-ruby-relations.md) | Ruby reader | the Ruby reader: relations, gems, services, databases and variables |
| [27d](/spec/27d-ruby-examples.md) | Ruby reader | the Ruby reader: examples, tests, data, order of work, size and speed |
| [27e](/spec/27e-ruby-rails-later.md) | Ruby reader | the Ruby reader after release A: routes, views and associations (B); jobs, addresses and the import map (C) |
| [28a](/spec/28a-content-and-static-folders.md) | Content and static folders | the rule, the parts, the lines, `shown at` and the stacks of the content folders (data, level 1) and the static folders (inside their App) |
| [28b](/spec/28b-content-and-static-work.md) | Content and static folders | the needs, the examples, the tests, the size and the order of work; release A (JavaScript and Ruby) is built |
| [29a](/spec/29a-description-file.md) | Description file | descriptions outside the code: the file of each App in `docs/ikarita/descriptions/`, the entry, the hash of the code, the sources, old text, the map folder, moves and removals |
| [29b](/spec/29b-description-file-command.md) | Description file | no choice, `ikarita describe`, the check, the hook and the agents, two branches |
| [29c](/spec/29c-description-file-page.md) | Description file | Edit and Commit in the card of a served page, the local server, the size, the tests, the order of work |
| [30a](/spec/30a-smooth-start.md) | Smooth start | The order of the ways to install, the install script, cargo binstall, `llms.txt`, the skill section "Show the map to the person", the tests |
| [30b](/spec/30b-agent-install.md) | Install by an agent | `setup.md`, the line to paste, its places on the site and in the README, how a robot finds the pages for agents, the tests |
| [31a](/spec/31a-php-reader.md) | PHP reader | the releases A, B and C, the files, the Apps, the words, the JavaScript of the app, the parser and its measures, the limits |
| [31b](/spec/31b-php-inside.md) | PHP reader | the folders and files, what is left out, the static folder, the descriptions, the hash of the code |
| [31c](/spec/31c-php-relations.md) | PHP reader | the class names, `require`, the packages, the services, the database engine, the variables |
| [31d](/spec/31d-php-examples.md) | PHP reader | the examples, the tests, the slices of release A with the first checkpoint, the size, the speed, the risks |
| [31e](/spec/31e-php-routes-views.md) | PHP reader | release B: the routes, the views and the commands |
| [31f](/spec/31f-php-jobs-addresses.md) | PHP reader | release C: the jobs, the addresses, the content folders, the calls of the JavaScript |
| [31g](/spec/31g-php-decisions.md) | PHP reader | the decisions D552 to D586 with their marks, out of scope (also WordPress), the sources |
| [32a](/spec/32a-python-reader.md) | Python reader | the releases A, B and C, the files, the Apps, the words, the tags |
| [32b](/spec/32b-python-inside.md) | Python reader | the folders and files, `__init__.py`, what is left out, the static folders, the descriptions, the docstrings and the hash of the code |
| [32c](/spec/32c-python-relations.md) | Python reader | the imports, the re-exports, the roots, the names in strings, the packages of the repository |
| [32d](/spec/32d-python-services.md) | Python reader | the services, the AI and data work, the database engine, the variables, the first rows of `pypi` |
| [32e](/spec/32e-python-examples.md) | Python reader | the parser and its measures, the limits, the examples, the tests, the slices of release A, the risks |
| [32f](/spec/32f-python-routes-commands.md) | Python reader | release B: the routes, the templates, the commands, the tools of an MCP server |
| [32g](/spec/32g-python-jobs-addresses.md) | Python reader | release C: the jobs, the addresses, the content folders, the notebooks, the calls of the JavaScript |
| [32h](/spec/32h-python-decisions.md) | Python reader | the decisions for the lead, the rows D610 to D640, out of scope, the sources, what is not verified |
| [33a](/spec/33a-request-map.md) | The path of a request | the picture of an App that follows the folder tree and a request, the list "Parts", the card of the routes |
| [33b](/spec/33b-request-map-work.md) | The path of a request | the data, the layout, the releases, the tests and the decisions |
| [33c](/spec/33c-request-map-rust.md) | The path of a request in Rust | the three columns, the helpers, the shared lines, the words `can` and `for`, what the map covers |
| [33d](/spec/33d-request-map-rust-work.md) | The path of a request in Rust | the routes, the steps, the tables, the templates, the example, the speed, the order of work |
| [33e](/spec/33e-request-map-go.md) | The path of a request in Go | the routes of five libraries, the steps, the tables of SQL and GORM, the pages, the example, the measures, the limits |
| [33f](/spec/33f-request-map-rails.md) | The path of a request in Rails | the picture, the facts of the Ruby reader, the tables, the e-mails, the example, the comparison with public apps |
| [33g](/spec/33g-request-map-nextjs.md) | The path of a request in Next.js | the folder that is its own addresses, the way back from the browser, the facts of the JavaScript reader, the addresses to check, the example, the comparison with public apps |
| [33h](/spec/33h-request-map-rails-addresses.md) | The addresses to check in Rails | what a route can use, the events of a record, what is approximate, what gives no address, what the list can miss, the comparison with public apps |
| [33i](/spec/33i-inside-a-folder.md) | The inside of a folder | who asks an open folder, its files as rows, only the files outside that it uses, the tables and the services, the words on the lines, the limits |
| [33k](/spec/33k-request-map-python.md) | The path of a request in a FastAPI app | the steps for Python and their order, the ways in, the forms that the reader follows, the gaps and their words, the plan on nine public apps |
| [33l](/spec/33l-request-map-python-orm.md) | The tables of SQLAlchemy and SQLModel | which class is a table, what is a read and a write, what the library does by itself, the words of the gaps, and the proof with the statements of the tests |
| [34a](/spec/34a-read-files.md) | Read a file | the text of a file over the map of a served page: Markdown as a document, other text with line numbers; the safety, the limits, the history, the tests |
| [35a](/spec/35a-follow-one-address.md) | Follow one address | how a person chooses an address, its way in the first picture, the card in words, the tables of CakePHP and Laravel, the data |
| [35b](/spec/35b-follow-one-address-rust.md) | Follow one address in a Rust app | the facts of the Rust reader, the words of the card, the picture, the limits, the check with public apps |
| [36a](/spec/36a-where-and-why.md) | Where and why the code changed | the list of the commits with their reasons in the view Change, one change on the picture, the source of the words, the address, what never leaves the computer, the rule for agents |
| [36b](/spec/36b-address-before-after.md) | What an address does now that it did not do before | the lines `+` and `−` in the card of a change, the signs on the picture of an address, the card of a table with the place that makes it, what each language gives, the time |
| [37a](/spec/37a-pull-request-comment.md) | A comment in the pull request | the content and its limits, how to turn it on, forks, the escaping, other hosts, what the tool cannot give today, the steps |
| [37b](/spec/37b-comment-command.md) | `ikarita comment` | the options and the help, how each number is made, the JSON, the CI job, what a hostile pull request can do |
| [38a](/spec/38a-only-the-change.md) | The change stands out | what is quiet in the view Change, how strong a quiet box is, the bytes, what it does not solve |

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D2, D10, D13, D18, D19, D21 | What ikarita is |
| D8, D33, D38, D45, D46, D48, D53, D55–D58, D60–D62, D66–D68, D70, D74, D82, D83, D85, D86, D91, D94, D100, D106, D110, D111 | What v0 contains |
| D9, D23, D25, D29, D37, D39, D45, D54, D57, D90, D107, D108 | What v0 does not contain |
| D18, D30, D54–D57, D59, D62–D65, D69, D71–D73, D76, D84, D108, D119 | The rules that apply everywhere |
| D105 | How to read the spec; The files in reading order |

# Related

- [The words](/spec/01b-words.md)
- [After v0](/spec/17-after-v0.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The build order](/spec/16c-build-order.md)
