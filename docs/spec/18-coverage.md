---
type: Spec
title: "ikarita v0 spec — coverage of the decisions"
description: "Gives, for each decision D1 to D160, the spec file and the section that state it as a rule, or the file that names it as after v0, or the note that the decision is about the design effort and not about the product."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-29T09:45:00+09:00" }
---

This file is the last file of the spec of v0 (D105); the files `19a` to
`19e` came after it, for `0.1.0-alpha.5`. It gives one row for each
decision of the owner, D1 to D160. A row names the spec file and the
section that state the decision as a rule. When a later decision changes
an earlier one, the row of the earlier one names the later one, and the
spec follows the later one.

This file adds no rule. A builder does not need it to build. It lets a
reviewer see that no decision is missing.

# The words of the table

- A link names a spec file, then the section, after `:`.
- "After v0" means that [After v0](/spec/17-after-v0.md) names the
  decision as a later thing, with the door that v0 keeps open.
- "About the design effort" means that the decision is about how the
  design was made, not a rule of the product.

# The decisions

| # | Short name | Where it is covered |
| --- | --- | --- |
| D1 | The destination is a spec | About the design effort; not a rule of the product. |
| D2 | The first reader is the owner | Made simpler by D19. [01a](/spec/01a-overview.md): What ikarita is |
| D3 | A clear, current view of the architecture | [01a](/spec/01a-overview.md): What ikarita is; [11a](/spec/11a-freshness-hooks.md): The rule |
| D4 | Generic, not for one project | [01a](/spec/01a-overview.md): What ikarita is, The rules that apply everywhere (no configuration file); [03g](/spec/03g-reader-rules.md): The rules |
| D5 | Rust first; other languages later | Sharpened by D17. [01a](/spec/01a-overview.md): What v0 contains; [03b](/spec/03b-example-repositories.md): Adding a reader after v0 |
| D6 | The design record in this repository | About the design effort; not a rule of the product. |
| D7 | The change view is in scope | [07c](/spec/07c-core-change.md): the whole file; [12c](/spec/12c-page-views.md): The change view; [13a](/spec/13a-compared-point.md): the whole file |
| D8 | Compare with the last look, or any point | [13a](/spec/13a-compared-point.md): The looks, The compared point; [14a](/spec/14a-sharing.md): The snapshot |
| D9 | Module and crate level; functions later | [01a](/spec/01a-overview.md): What v0 does not contain; after v0: [17](/spec/17-after-v0.md): Parts (the function level) |
| D10 | No update depends on agent memory | [01a](/spec/01a-overview.md): What ikarita is; [11a](/spec/11a-freshness-hooks.md): The rule; [15](/spec/15-skill.md): What the skill is |
| D11 | One view covers one repository | [01a](/spec/01a-overview.md): What ikarita is; after v0: [17](/spec/17-after-v0.md): Platforms and scale |
| D12 | Markdown in the repository and an interactive view | [09a](/spec/09a-committed-map.md): the introduction; [12a](/spec/12a-interactive-page.md): What the page is |
| D13 | Current on `development` and `main` | [01a](/spec/01a-overview.md): What ikarita is; [11a](/spec/11a-freshness-hooks.md): The rule |
| D14 | The view shows impact | [07d](/spec/07d-core-impact.md): the whole file; [12c](/spec/12c-page-views.md): The impact view |
| D15 | Inspirations, not requirements | About the design effort; not a rule of the product. D91 later decided the tool behind the interactive page. |
| D16 | Open source from the start | The rule of the product is the licence of D63: [16a](/spec/16a-repository.md): The workspace. Otherwise about the design effort. |
| D17 | Rust and Go first | [01a](/spec/01a-overview.md): What v0 contains; after v0: [17](/spec/17-after-v0.md): Sources and readers (other languages) |
| D18 | No manual setup for each repository | [01a](/spec/01a-overview.md): The rules that apply everywhere; [03g](/spec/03g-reader-rules.md): The rules; [11b](/spec/11b-freshness-setup.md): The setup |
| D19 | In v0 the reader is a developer | [01a](/spec/01a-overview.md): What ikarita is |
| D20 | A tool that keeps improving | Sharpened by D55. [15](/spec/15-skill.md): What the skill is; after v0: [17](/spec/17-after-v0.md): Forms of the tool and agents (how ikarita keeps improving) |
| D21 | The goal after v0: more readers | [01a](/spec/01a-overview.md): What ikarita is; after v0: [17](/spec/17-after-v0.md): The goal after v0 |
| D22 | Shareable by a web link | The domain is chosen by D88. [14a](/spec/14a-sharing.md): The two ways to share, The link |
| D23 | A read-only link; comments later | [14a](/spec/14a-sharing.md): The two ways to share; after v0: [17](/spec/17-after-v0.md): Sharing |
| D24 | A new core, not a fork | [17](/spec/17-after-v0.md): Out of scope of ikarita; [16a](/spec/16a-repository.md): The crates |
| D25 | Only the cheap and exact layer | [04a](/spec/04a-rust-reader.md): Rules for the whole reader; [05a](/spec/05a-go-reader.md): Rules for the whole reader; after v0: [17](/spec/17-after-v0.md): Sources and readers |
| D26 | ikarita draws its own views; Mermaid in markdown | Completed by D91, narrowed by D100 and D114. [09b](/spec/09b-committed-map-pictures.md): The pictures; [12a](/spec/12a-interactive-page.md): What the page is; [17](/spec/17-after-v0.md): Out of scope of ikarita |
| D27 | Its own model; export later | [02a](/spec/02a-parts.md), [02c](/spec/02c-map-data.md): the model; after v0: [17](/spec/17-after-v0.md): Forms of the tool and agents (export) |
| D28 | Each part and relation links to the code | [02a](/spec/02a-parts.md): The link to the code; [09c](/spec/09c-committed-map-pages.md): Links; [12e](/spec/12e-page-card.md): Uses, Used by, Code |
| D29 | Flow view later; a shape for each kind | Changed by D37 (no groups). [09b](/spec/09b-committed-map-pictures.md): The pictures (the box of a part); [12b](/spec/12b-page-map.md): The box of a part; after v0: [17](/spec/17-after-v0.md): Views |
| D30 | The name is in one place | Replaced in its name by D62; the rule stays. [16a](/spec/16a-repository.md): The name in one place; [10a](/spec/10a-commands.md): The commands |
| D31 | A tree of parts; Go packages flat | [02a](/spec/02a-parts.md): The tree of parts, Labels; [04b](/spec/04b-rust-modules.md): Modules; [05a](/spec/05a-go-reader.md): Go modules, Go packages; [07b](/spec/07b-core-levels.md): The levels |
| D32 | Two words: part and kind | [01b](/spec/01b-words.md): The words of ikarita; [02a](/spec/02a-parts.md): Kinds; [09b](/spec/09b-committed-map-pictures.md): The words of a page |
| D33 | The parts of v0; entry points are lists | [02a](/spec/02a-parts.md): Kinds; [02b](/spec/02b-part-content.md): Entry points and pages; [12b](/spec/12b-page-map.md): The box of a part; after v0: [17](/spec/17-after-v0.md): Parts (external services) |
| D34 | A stable name; a rename is removed and added | [02d](/spec/02d-stable-names.md): Stable names; [07c](/spec/07c-core-change.md): The change of a part; after v0: [17](/spec/17-after-v0.md): Relations (a renamed part as one part) |
| D35 | What is not a part | [02a](/spec/02a-parts.md): Kinds (what is not a part), Tags; [04a](/spec/04a-rust-reader.md): How the reader finds its files, Crates; [05a](/spec/05a-go-reader.md): Go packages |
| D36 | The label says the output | [02a](/spec/02a-parts.md): Outputs; [04a](/spec/04a-rust-reader.md): Crates (the output); [05a](/spec/05a-go-reader.md): Go packages; [09b](/spec/09b-committed-map-pictures.md): The pictures (the label) |
| D37 | No groups in v0 | [01a](/spec/01a-overview.md): What v0 does not contain; after v0: [17](/spec/17-after-v0.md): Views (groups) |
| D38 | Three views of one map; same places | [12c](/spec/12c-page-views.md): The three views; [08a](/spec/08a-places-rows.md): The boxes of now and the boxes of the change view |
| D39 | Flow, data and deployment views later | After v0: [17](/spec/17-after-v0.md): Views; [01a](/spec/01a-overview.md): What v0 does not contain |
| D40 | Markdown: structure and neighbours; no change view | Changed by D114 (the limit). [09a](/spec/09a-committed-map.md): the introduction; [09b](/spec/09b-committed-map-pictures.md): The pictures; [09c](/spec/09c-committed-map-pages.md): The page of a part (neighbours) |
| D41 | A picture for each part with parts inside | Sharpened by D110. [07b](/spec/07b-core-levels.md): The levels; [09b](/spec/09b-committed-map-pictures.md): The pictures; [12d](/spec/12d-page-tree-path.md): The path |
| D42 | Start at level 1; automatic open | Sharpened by D109; the spec follows D109. [07b](/spec/07b-core-levels.md): Where the page starts; [12f](/spec/12f-page-position-keys.md): Home and the start |
| D43 | The card and its items | Sharpened by D110. [12e](/spec/12e-page-card.md): When the card shows, The sections, in order; [09c](/spec/09c-committed-map-pages.md): The page of a part |
| D44 | "Changed" when a part inside changed | [07c](/spec/07c-core-change.md): The change of a part; [12c](/spec/12c-page-views.md): The marks |
| D45 | One relation, "uses" | [02b](/spec/02b-part-content.md): The relation "uses"; [04c](/spec/04c-rust-relations.md): Relations; [05b](/spec/05b-go-content.md): Relations; after v0: [17](/spec/17-after-v0.md): Relations |
| D46 | The map says what it did not look for | [02b](/spec/02b-part-content.md): What the map did not look for; [04d](/spec/04d-rust-patterns.md), [05c](/spec/05c-go-patterns.md), [06a](/spec/06a-wrangler-reader.md): what each reader did not look for; [09c](/spec/09c-committed-map-pages.md): The README page |
| D47 | Impact in both directions | [07d](/spec/07d-core-impact.md): the whole file; [12c](/spec/12c-page-views.md): The marks, The impact view |
| D48 | Exact solid, approximate dashed | [02b](/spec/02b-part-content.md): The relation "uses"; [07a](/spec/07a-core-map.md): The merge of the relations; [12b](/spec/12b-page-map.md): The line; [12e](/spec/12e-page-card.md): The sections, in order |
| D49 | Direct strong, indirect light | [07d](/spec/07d-core-impact.md): The walk; [07b](/spec/07b-core-levels.md): The neighbours of a part; [09c](/spec/09c-committed-map-pages.md): The page of a part (Uses and Used by); [12c](/spec/12c-page-views.md): The impact view |
| D50 | A relation shows on the containing parts | [07b](/spec/07b-core-levels.md): How a relation shows on a level |
| D51 | "May be affected" | [07c](/spec/07c-core-change.md): "May be affected"; [12c](/spec/12c-page-views.md): The marks |
| D52 | The description is the doc comment | [02b](/spec/02b-part-content.md): Descriptions; [04b](/spec/04b-rust-modules.md): Descriptions; [05b](/spec/05b-go-content.md): Descriptions; [07a](/spec/07a-core-map.md): The descriptions |
| D53 | The age of a description | Narrowed by D69 (only in the page). [13b](/spec/13b-description-age.md): the whole file; [07c](/spec/07c-core-change.md): "Description not updated"; [12e](/spec/12e-page-card.md): The sections, in order |
| D54 | No text of a language model in the map | [02b](/spec/02b-part-content.md): Descriptions; [15](/spec/15-skill.md): The text of the skill; [01a](/spec/01a-overview.md): The rules that apply everywhere |
| D55 | One tool and one small skill | [01a](/spec/01a-overview.md): What v0 contains; [15](/spec/15-skill.md): What the skill is |
| D56 | The tool is Rust; Go facts from `go` | [16a](/spec/16a-repository.md): The crates; [05a](/spec/05a-go-reader.md): The calls of go |
| D57 | `map`, `check`, `open`; no configuration; JSON | [10a](/spec/10a-commands.md): The commands, Configuration and input, JSON output; [10b](/spec/10b-commands-map-check.md): the whole file; [10c](/spec/10c-commands-open-skill.md): ikarita hook; [10d](/spec/10d-commands-output.md): The JSON results; [11a](/spec/11a-freshness-hooks.md): The command `ikarita hook <event>`; after v0: [17](/spec/17-after-v0.md): Forms of the tool and agents (MCP server) |
| D58 | The two jobs of the skill | [15](/spec/15-skill.md): What the skill is, The text of the skill |
| D59 | One binary; no build, no network, no partial map | [01a](/spec/01a-overview.md): The rules that apply everywhere; [03a](/spec/03a-reader-boundary.md): Outside commands; [03e](/spec/03e-command-runner.md): the whole file; [10a](/spec/10a-commands.md): No partial map; [03g](/spec/03g-reader-rules.md): The rules |
| D60 | The binary contains the skill | [10c](/spec/10c-commands-open-skill.md): ikarita skill; [15](/spec/15-skill.md): Where ikarita skill installs it |
| D61 | `open` writes one page | [10c](/spec/10c-commands-open-skill.md): ikarita open; [12a](/spec/12a-interactive-page.md): What the page is |
| D62 | The name is "ikarita" | [16a](/spec/16a-repository.md): The workspace, The name in one place; [10a](/spec/10a-commands.md): The commands |
| D63 | The licence `MIT OR Apache-2.0` | [16a](/spec/16a-repository.md): The workspace; [16d](/spec/16d-libraries.md): The allowed licences; [15](/spec/15-skill.md): The header; [14b](/spec/14b-share-service.md): The licence and the notice; [03g](/spec/03g-reader-rules.md): The rules |
| D64 | The map belongs to the owner of the repository | [12a](/spec/12a-interactive-page.md): What the page is (the order of the file); [14b](/spec/14b-share-service.md): The licence and the notice |
| D65 | A contributor gives the same licence | [16a](/spec/16a-repository.md): The workspace; [16d](/spec/16d-libraries.md): The allowed licences; [03g](/spec/03g-reader-rules.md): The rules |
| D66 | The map is committed with the code | [11a](/spec/11a-freshness-hooks.md): The rule, The tree that each command reads; [09a](/spec/09a-committed-map.md): The folder |
| D67 | A git hook at each commit and local merge | Completed by D120. [11a](/spec/11a-freshness-hooks.md): The rule, The command `ikarita hook <event>` |
| D68 | CI runs `check`; CI does not repair | [11c](/spec/11c-freshness-ci.md): The CI job file; [10b](/spec/10b-commands-map-check.md): ikarita check; [10a](/spec/10a-commands.md): Exit codes |
| D69 | The committed map depends only on the code | [09a](/spec/09a-committed-map.md): the introduction, The header; [09b](/spec/09b-committed-map-pictures.md): The byte rules; [13a](/spec/13a-compared-point.md): Commands and the git history; [03g](/spec/03g-reader-rules.md): The rules |
| D70 | Setup with no step to remember | Sharpened by D121. [11b](/spec/11b-freshness-setup.md): When the tool touches the hooks, Installing the hooks, The setup; [11c](/spec/11c-freshness-ci.md): The CI job file |
| D71 | The tool owns `docs/ikarita/` | [09a](/spec/09a-committed-map.md): The folder (the safety rule); [11b](/spec/11b-freshness-setup.md): What the tool owns in `docs/ikarita/` |
| D72 | Nobody solves a conflict by hand | Sharpened by D122. [11d](/spec/11d-freshness-merges.md): the whole file; [09b](/spec/09b-committed-map-pictures.md): The byte rules; [03g](/spec/03g-reader-rules.md): The rules |
| D73 | The hook never stops a commit | [11a](/spec/11a-freshness-hooks.md): Failures of a hook; [10a](/spec/10a-commands.md): Exit codes; [11b](/spec/11b-freshness-setup.md): The hook scripts |
| D74 | Three readers | [03a](/spec/03a-reader-boundary.md): Readers and the core; [04a](/spec/04a-rust-reader.md), [05a](/spec/05a-go-reader.md), [06a](/spec/06a-wrangler-reader.md) |
| D75 | A reader is Rust code inside the binary | [03a](/spec/03a-reader-boundary.md): Readers and the core, Outside commands; [03e](/spec/03e-command-runner.md): The outside commands; after v0: [17](/spec/17-after-v0.md): Sources and readers |
| D76 | A reader gives facts only | [03a](/spec/03a-reader-boundary.md): Readers and the core; [03g](/spec/03g-reader-rules.md): The rules; [16a](/spec/16a-repository.md): The crates |
| D77 | Example repositories for each reader | [03b](/spec/03b-example-repositories.md): The example repositories; [03d](/spec/03d-small-examples.md): the whole file; [16b](/spec/16b-tests-release.md): The suites |
| D78 | A relation to a part of a different reader | [03a](/spec/03a-reader-boundary.md): The boundary; [07e](/spec/07e-core-join.md): the whole file; [06b](/spec/06b-wrangler-stores.md): Shared names |
| D79 | Patterns are small units with examples | [03c](/spec/03c-patterns.md): Patterns; [04d](/spec/04d-rust-patterns.md): Entry points and pages; [05c](/spec/05c-go-patterns.md): Rules for each Go pattern |
| D80 | A shared link opens a fixed snapshot | [14a](/spec/14a-sharing.md): The two ways to share, The snapshot; [13b](/spec/13b-description-age.md): What a snapshot holds of the change view; after v0: [17](/spec/17-after-v0.md): Sharing |
| D81 | The position is in the link | [12f](/spec/12f-page-position-keys.md): The position, The address and the history, Share position; [10a](/spec/10a-commands.md): The position text |
| D82 | Two ways to share: the file and the link | [14a](/spec/14a-sharing.md): The two ways to share; [10c](/spec/10c-commands-open-skill.md): ikarita open (`--out`) |
| D83 | The share service cannot read the map | [14d](/spec/14d-share-lock.md): The lock; [14a](/spec/14a-sharing.md): The link; [14b](/spec/14b-share-service.md): The stored object; [14f](/spec/14f-share-service-safety.md): What an operator can and cannot see |
| D84 | `share` sends only data; views of each version | [14b](/spec/14b-share-service.md): The views; [14c](/spec/14c-share-commands.md): ikarita share; [16a](/spec/16a-repository.md): The view |
| D85 | 30 days by default, up to 90; `unshare` | [14b](/spec/14b-share-service.md): Expiry; [14c](/spec/14c-share-commands.md): ikarita share, The local record, ikarita unshare |
| D86 | Rust on Workers with R2; no database | [14b](/spec/14b-share-service.md): The parts of the service, Limits; [16a](/spec/16a-repository.md): The share service |
| D87 | The service code is in this repository | [14f](/spec/14f-share-service-safety.md): Hosting your own service; [14b](/spec/14b-share-service.md): The parts of the service; [14a](/spec/14a-sharing.md): The link (the address of the service) |
| D88 | Links under `ikarita.dev/s/` | [14a](/spec/14a-sharing.md): The link |
| D89 | A shared page says what it is | [14e](/spec/14e-shared-page.md): The line of a shared page; [14a](/spec/14a-sharing.md): The snapshot; [13b](/spec/13b-description-age.md): What a snapshot holds of the change view |
| D90 | The private link is after v0 | [14f](/spec/14f-share-service-safety.md): Hosting your own service; [14a](/spec/14a-sharing.md): The two ways to share; after v0: [17](/spec/17-after-v0.md): Sharing |
| D91 | ikarita draws the page itself | [12a](/spec/12a-interactive-page.md): What the page is; [08a](/spec/08a-places-rows.md): the introduction; [16a](/spec/16a-repository.md): The view; [16d](/spec/16d-libraries.md): The libraries |
| D92 | Rows; the same map gives the same picture | [08a](/spec/08a-places-rows.md): The rows, Placing the rows, The boxes of the change view only; [08b](/spec/08b-places-lines.md): Numbers and sameness |
| D93 | One form of line: the quiet line | Its colours are fixed by D115. [12b](/spec/12b-page-map.md): The line; [08b](/spec/08b-places-lines.md): the introduction |
| D94 | The reader always sees where they are | [12d](/spec/12d-page-tree-path.md): The tree, The path; [12f](/spec/12f-page-position-keys.md): The keys |
| D95 | The open part on top of its level; the frame | [08a](/spec/08a-places-rows.md): The frame and the box of the open part; [12b](/spec/12b-page-map.md): The box of the open part and the frame |
| D96 | The card over the right side | [12e](/spec/12e-page-card.md): When the card shows; [12b](/spec/12b-page-map.md): The fit, the size and the move; [08a](/spec/08a-places-rows.md): Each level and each view |
| D97 | Two grounds: ink and paper | [12g](/spec/12g-page-grounds-tests.md): The two grounds |
| D98 | The look of the page | [12g](/spec/12g-page-grounds-tests.md): The look; [12b](/spec/12b-page-map.md): The box of a part; after v0: [17](/spec/17-after-v0.md): The interactive page (the font file) |
| D99 | A mark is never a colour only | [12c](/spec/12c-page-views.md): The marks, The change view; [07c](/spec/07c-core-change.md): The counts of a level |
| D100 | Level pages: list by row; picture when small | Changed by D114. [09b](/spec/09b-committed-map-pictures.md): The limit of a picture, The list of the parts by row |
| D101 | A small OKF header on each page | [09a](/spec/09a-committed-map.md): The header; [09c](/spec/09c-committed-map-pages.md): The README page |
| D102 | The large card | [12e](/spec/12e-page-card.md): The large card; [12d](/spec/12d-page-tree-path.md): The tree |
| D103 | Three areas: bar, aside, stage | [12a](/spec/12a-interactive-page.md): The three areas, The bar; [14e](/spec/14e-shared-page.md): The pages of the service |
| D104 | A click on "ikarita" goes home | Sharpened by D109. [12f](/spec/12f-page-position-keys.md): Home and the start; [12a](/spec/12a-interactive-page.md): The bar |
| D105 | The files of the spec and the build order | [01a](/spec/01a-overview.md): The files in reading order; [16c](/spec/16c-build-order.md): the whole file; this file |
| D106 | The entry-point patterns of v0 | [03c](/spec/03c-patterns.md): Patterns; [04d](/spec/04d-rust-patterns.md): Entry points and pages; [05c](/spec/05c-go-patterns.md): the patterns |
| D107 | Named as after v0 | After v0: [17](/spec/17-after-v0.md): Freshness, The interactive page; [12a](/spec/12a-interactive-page.md): A narrow window; [12h](/spec/12h-page-narrow.md): the layout for it; [03f](/spec/03f-example-shop.md): Purpose (the accepted page) |
| D108 | macOS and Linux; `cargo install`, Releases | [16a](/spec/16a-repository.md): The rules of the code; [16b](/spec/16b-tests-release.md): The release; after v0: [17](/spec/17-after-v0.md): Platforms and scale |
| D109 | The automatic open only at the start and home | [07b](/spec/07b-core-levels.md): Where the page starts; [12f](/spec/12f-page-position-keys.md): Home and the start; [12d](/spec/12d-page-tree-path.md): The tree, The path |
| D110 | One page for each part | [09a](/spec/09a-committed-map.md): The folder, The file of each part; [09c](/spec/09c-committed-map-pages.md): The page of a part |
| D111 | Interface types Worker and Desktop | [02b](/spec/02b-part-content.md): Entry points and pages; [04d](/spec/04d-rust-patterns.md): Entry points and pages |
| D112 | The description of a Go module | [05b](/spec/05b-go-content.md): Descriptions; [05a](/spec/05a-go-reader.md): Go modules; [15](/spec/15-skill.md): The text of the skill (`doc.go`) |
| D113 | The order of the items of a part page | [09c](/spec/09c-committed-map-pages.md): The page of a part; [09a](/spec/09a-committed-map.md): The header |
| D114 | One limit for each Mermaid picture | [09b](/spec/09b-committed-map-pictures.md): The limit of a picture; [09c](/spec/09c-committed-map-pages.md): The page of a part |
| D115 | The colours of the marks and of the line | [12c](/spec/12c-page-views.md): The marks; [12g](/spec/12g-page-grounds-tests.md): The two grounds (the colour tokens); [12b](/spec/12b-page-map.md): The line |
| D116 | The name of a data store | [06b](/spec/06b-wrangler-stores.md): The identity of an entry, Which entries are one data store, Stable names and labels; [02d](/spec/02d-stable-names.md): Stable names |
| D117 | The description of a crate on the box | [02b](/spec/02b-part-content.md): Descriptions; [04b](/spec/04b-rust-modules.md): Descriptions; [12e](/spec/12e-page-card.md): The sections, in order |
| D118 | A module written inside a file is a part | [02a](/spec/02a-parts.md): Kinds (what is not a part); [04b](/spec/04b-rust-modules.md): Modules |
| D119 | At most 350 lines in a file of the code | [16a](/spec/16a-repository.md): The rules of the code; [01a](/spec/01a-overview.md): The rules that apply everywhere |
| D120 | The hook replaces a merge commit | [11a](/spec/11a-freshness-hooks.md): The rule, The command `ikarita hook <event>`, Which git events give a right map; [11e](/spec/11e-freshness-replace.md): the whole file |
| D121 | `core.hooksPath`: no hook, a warning | [11b](/spec/11b-freshness-setup.md): Installing the hooks, The check of the hooks; [10d](/spec/10d-commands-output.md): The messages; [15](/spec/15-skill.md): The text of the skill |
| D122 | The one conflict in `docs/ikarita/` | [11d](/spec/11d-freshness-merges.md): The cases, The repair after a conflict in the map folder; [09a](/spec/09a-committed-map.md): The folder |
| D123 | The Mermaid limit | [09b](/spec/09b-committed-map-pictures.md): The limit of a picture |
| D124 | A test module only by `#[cfg(test)]` | [04b](/spec/04b-rust-modules.md): Test modules |
| D125 | The fixed list of the tags of the Rust reader | [04a](/spec/04a-rust-reader.md): Tags |
| D126 | What makes a part "changed" (its files) | [02b](/spec/02b-part-content.md): The files of a part |
| D127 | A file with a syntax error does not stop the tool | [03a](/spec/03a-reader-boundary.md): A file that cannot be parsed |
| D128 | The outputs of a Worker and of a desktop app | [04a](/spec/04a-rust-reader.md): The output |
| D129 | `worker::Router` routes are not in v0 | [04d](/spec/04d-rust-patterns.md): Worker handlers; after v0: [17](/spec/17-after-v0.md): Sources and readers |
| D130 | One name space for the modules of a crate | [02d](/spec/02d-stable-names.md): Crates with a library and binaries |
| D131 | The label `.` of the root package of a Go module | [02a](/spec/02a-parts.md): Labels |
| D132 | A Rust relation goes to the deepest module | [04c](/spec/04c-rust-relations.md): use lines and paths in Rust code |
| D133 | Data stores with the same binding name; no identifiers | Completes D116. [06b](/spec/06b-wrangler-stores.md): Which entries are one data store, Stable names and labels, Facts |
| D134 | A Wrangler field of a wrong type; two Wrangler files in a folder | [06a](/spec/06a-wrangler-reader.md): How the reader finds its files, Errors |
| D135 | No part moves between the three views | [08a](/spec/08a-places-rows.md): The boxes of now and the boxes of the change view, The boxes of the change view only |
| D136 | A binding name goes to the Wrangler file of its Worker | [07e](/spec/07e-core-join.md): The rule |
| D137 | The Go reader uses one fixed system | [05a](/spec/05a-go-reader.md): Sameness |
| D138 | A second `open` at the same commit | [13a](/spec/13a-compared-point.md): When a look is recorded, The default rule |
| D139 | "Changed" also when a field of the box is different | [07c](/spec/07c-core-change.md): What "changed" compares |
| D140 | The script calculates the impact view | [07d](/spec/07d-core-impact.md): Where the walk runs |
| D141 | Dates on the page | [13b](/spec/13b-description-age.md): When the description last changed, The words of the card |
| D142 | The limits of the share service | [14b](/spec/14b-share-service.md): Limits; [14d](/spec/14d-share-lock.md): What the browser needs |
| D143 | Own hosting behind a sign-in | [14f](/spec/14f-share-service-safety.md): Hosting your own service |
| D144 | The home page of the share service (replaced by D180) | [14e](/spec/14e-shared-page.md): The pages of the service |
| D145 | The quiet lines of the change view and the impact view | [12c](/spec/12c-page-views.md): A mark on a line in the change view, The impact view |
| D146 | Links to the code go to GitHub only | [12e](/spec/12e-page-card.md): A place in the code |
| D147 | Words of the interface | [12a](/spec/12a-interactive-page.md): The bar, The size of the picture; [12e](/spec/12e-page-card.md): What it does |
| D148 | The name in more places, from one definition | [16a](/spec/16a-repository.md): The name in one place |
| D149 | Where the skill is installed; `doc.go` | [15](/spec/15-skill.md): Where ikarita skill installs it, The text of the skill |
| D150 | Readable file names of the committed map; foreign files | [09a](/spec/09a-committed-map.md): Which files are files of ikarita, The file of each part |
| D151 | ikarita maps its own repository | [The build order](/spec/16c-build-order.md), step 13 |
| D152 | The build order has 21 steps (22 with D163); one crate for each reader | [16c](/spec/16c-build-order.md): the introduction, The steps; [16a](/spec/16a-repository.md): The crates |
| D153 | The made-up changes of `example-fleet-before` | [03b](/spec/03b-example-repositories.md): example-fleet-before |
| D154 | The README records the version of the tool | [11c](/spec/11c-freshness-ci.md): The versions; [09a](/spec/09a-committed-map.md): the introduction; [09b](/spec/09b-committed-map-pictures.md): The byte rules |
| D155 | The CI job installs with `cargo install --locked` | [11c](/spec/11c-freshness-ci.md): The CI job file |
| D156 | The memory on macOS with a hostile repository is a known limit; the readers parse in a child process before M4 | [03e](/spec/03e-command-runner.md): The parse child; [04b](/spec/04b-rust-modules.md): The parse child, The memory of the reader; [05a](/spec/05a-go-reader.md): The parse child (D163) |
| D157 | A version can have a pre-release part; the order of SemVer 2.0 §11 | [11c](/spec/11c-freshness-ci.md): The versions; [16b](/spec/16b-tests-release.md): The release; [10d](/spec/10d-commands-output.md): `tool-older` |
| D158 | The release publishes to crates.io with Trusted Publishing | [16b](/spec/16b-tests-release.md): The release (steps 4 and 8) |
| D159 | The page of the crate on crates.io is `crates-io.md` | [16a](/spec/16a-repository.md): The tree of folders; [16b](/spec/16b-tests-release.md): The CI (`lint`), The release (step 8) |
| D160 | A replaced commit copies the committer of the old commit | [11e](/spec/11e-freshness-replace.md): Replacing HEAD with a tree, The committer |
| D180 | The site: its look, its pages, and D98, D103 and D107 only for a map | [14e](/spec/14e-shared-page.md): The headers, The pages of the service; [14b](/spec/14b-share-service.md): The API, version 1; [12a](/spec/12a-interactive-page.md): The three areas; [16b](/spec/16b-tests-release.md): The version of the site |
| D181 | The two fonts of the site, with `OFL-1.1` | [16d](/spec/16d-libraries.md): The allowed licences; [14e](/spec/14e-shared-page.md): The pages of the service |
| D182 | One script makes the pictures of the site | [14e](/spec/14e-shared-page.md): The pages of the service; [16a](/spec/16a-repository.md): The share service |
| D183 | The page `Commands` is the help of the program | [14e](/spec/14e-shared-page.md): The pages of the service; [16b](/spec/16b-tests-release.md): The page |
| D202 | The site says where ikarita runs: the hero and Install | [14e](/spec/14e-shared-page.md): The pages of the service, Tests (6) |
| D204 | Five roles, the same in each language | [02a](/spec/02a-parts.md): Roles, Kinds; [03a](/spec/03a-reader-boundary.md): The boundary; [01b](/spec/01b-words.md): The words; [12b](/spec/12b-page-map.md): The shape of each role |
| D208 | tree-sitter for the new readers, Rust 1.89 | [19a](/spec/19a-js-reader.md): The parser; [16d](/spec/16d-libraries.md): The libraries |
| D214 | Format 2: role, form and word; kinds are open | [02c](/spec/02c-map-data.md): The map data, The version field; [02a](/spec/02a-parts.md): Kinds; [14a](/spec/14a-sharing.md): The snapshot |
| D215 | Two forms of the shape of a code part | [02a](/spec/02a-parts.md): Kinds; [12b](/spec/12b-page-map.md): The shape of each role; [09b](/spec/09b-committed-map-pictures.md): The box of a part |
| D216 | The shape and the sign of an outside service and a job | [12b](/spec/12b-page-map.md): The sign of a role; [12c](/spec/12c-page-views.md): The legend of each view; [12d](/spec/12d-page-tree-path.md): The rows; [09c](/spec/09c-committed-map-pages.md): The heading and the facts |
| D217 | The core has no rule for one reader | [03a](/spec/03a-reader-boundary.md): The facts, The core checks the facts; [02b](/spec/02b-part-content.md): The relation "uses", The files of a part; [07e](/spec/07e-core-join.md): Words of this file |
| D218 | The path of a page comes from the role | [09a](/spec/09a-committed-map.md): The path of each role; [02d](/spec/02d-stable-names.md): Grammar |
| D219 | Three things that wait, before the release of format 2 | Done: D230, D231 and D233 |
| D220 | The parts of TypeScript and JavaScript | [19a](/spec/19a-js-reader.md): The Apps; [19b](/spec/19b-js-inside.md): Folders and files |
| D221 | What is an App, and when a `package.json` only holds tools | [19a](/spec/19a-js-reader.md): The Apps |
| D222 | True folders, and the index file is a box | [19b](/spec/19b-js-inside.md): Folders and files |
| D223 | What is left out, and the one-time helpers | [19b](/spec/19b-js-inside.md): What is left out, One-time helpers |
| D224 | Each import is exact or is counted; a type import counts | [19c](/spec/19c-js-imports.md): the whole file |
| D225 | The line from a Worker to its website | [19d](/spec/19d-served-website.md): the whole file; [06a](/spec/06a-wrangler-reader.md): Relations |
| D226 | A `//` text at the start of a file is its description | [19b](/spec/19b-js-inside.md): Descriptions |
| D227 | Words, tags and outputs only from data | [19a](/spec/19a-js-reader.md): The word, the outputs and the tags |
| D228 | The limits, and a broken `package.json` does not stop the tool | [19a](/spec/19a-js-reader.md): The limits |
| D229 | The grammars, a file read in part, the speed | [19a](/spec/19a-js-reader.md): The parser, The speed |
| D230 | The list `notRead` | [02c](/spec/02c-map-data.md); [12a](/spec/12a-interactive-page.md): The line of facts; [09c](/spec/09c-committed-map-pages.md): The README page |
| D231 | The neutral `manifestDescription` | [02c](/spec/02c-map-data.md); [12e](/spec/12e-page-card.md): What it does; [14a](/spec/14a-sharing.md) |
| D232 | The list `leftOut` and the quiet line | [02c](/spec/02c-map-data.md); [19b](/spec/19b-js-inside.md): The quiet line; [12e](/spec/12e-page-card.md) |
| D233 | The legend of an approximate relation | [12c](/spec/12c-page-views.md): The legend of each view |
| D234 | The fact of a served folder, and one folder with two languages | [19d](/spec/19d-served-website.md): The fact; [19b](/spec/19b-js-inside.md): Folders and files |
| D235 | The loose files, and the word `folder` | [19a](/spec/19a-js-reader.md): The entries |
| D236 | Nothing to map with only a linter | [07a](/spec/07a-core-map.md): The run |
| D237 | The word of a library for a framework | [19a](/spec/19a-js-reader.md): The word |
| D238 | A website with no `index.html`, and no page in `docs/` | [19a](/spec/19a-js-reader.md): The word; [19b](/spec/19b-js-inside.md): Folders and files |
| D239 | Wider rows for a group of more than 40 boxes | [08a](/spec/08a-places-rows.md): The order of the rows |
| D240 | The words of the hero: the title and the subtitle | [14e](/spec/14e-shared-page.md): The pages of the service, Tests (6) |
| D241 | The word "level" is never shown to a person | [12a](/spec/12a-interactive-page.md): The title of the level; [09b](/spec/09b-committed-map-pictures.md), [09c](/spec/09c-committed-map-pages.md): the fixed texts |
| D242 | No chip that repeats the word of a part | [12b](/spec/12b-page-map.md): The text of a box of the level; [12e](/spec/12e-page-card.md): The head of the card |
| D243 | A click goes through a folder that is alone | [12b](/spec/12b-page-map.md): The text of a box of the level; [12f](/spec/12f-page-position-keys.md): The keys |
| D244 | The row width of a level of more than 40 boxes | [08a](/spec/08a-places-rows.md): The order of the rows |
| D246 | The texts name the four languages | [14e](/spec/14e-shared-page.md): The pages of the service |
| D247 | What ikarita needs for each language | [14e](/spec/14e-shared-page.md): The pages of the service |
| D248 | The release profile: `strip`, no link-time optimization | [16b](/spec/16b-tests-release.md): The release |
| D249 | No double word in the committed map | [09b](/spec/09b-committed-map-pictures.md): No double word |
| D272 | Code facts only; names of variables, never values | [21a](/spec/21a-services-databases.md): The rules that hold for each fact |
| D273 | A reviewed catalog; no guess | [21b](/spec/21b-catalog.md): The review of a row |
| D274 | The catalog: two text files in `ikarita-model` | [21b](/spec/21b-catalog.md): Where it lives; The format |
| D275 | The match of a package | [21b](/spec/21b-catalog.md): The match |
| D276 | One database box for each engine | [21a](/spec/21a-services-databases.md): The parts |
| D277 | One service box for each service | [21a](/spec/21a-services-databases.md): The parts |
| D278 | The catalog join | [21a](/spec/21a-services-databases.md): The catalog join |
| D279 | The variables of a service | [21a](/spec/21a-services-databases.md): VariableFact |
| D280 | A job only from a declared schedule | [21c](/spec/21c-jobs.md): What is a job |
| D281 | The job parts and the part that runs a job | [21c](/spec/21c-jobs.md): The parts; The relations of a job |
| D282 | The handlers of a JavaScript Worker | [21c](/spec/21c-jobs.md): The handlers of a JavaScript Worker |
| D283 | The card proves only; Not known from the code | [21d](/spec/21d-services-view.md): The card |
| D284 | The places and the pages of the new parts | [21d](/spec/21d-services-view.md): The pictures; The committed map |
| D285 | The committed map changes; format 3, snapshot 5 | [21d](/spec/21d-services-view.md): The committed map; The data |
| D286 | The style and the script at 180 KB | [21d](/spec/21d-services-view.md): The size of the style and the script |
| D287 | The owner's wish and the description comments | [21d](/spec/21d-services-view.md): What the owner asked for |
| D288 | What waits for 0.1.0-alpha.8 | [21d](/spec/21d-services-view.md): What waits for `0.1.0-alpha.8` |
| D289 | The speed of the readers | [21d](/spec/21d-services-view.md): The speed |
| D300 | The three parts of 0.1.0-alpha.8 | [22a](/spec/22a-addresses.md): the introduction; [22d](/spec/22d-addresses-view.md): What waits |
| D301 | An address; only its host; where a string does not count | [22a](/spec/22a-addresses.md): The rules; Where a string does not count |
| D302 | A fixed host; hosts that are never a service | [22a](/spec/22a-addresses.md): What an address is |
| D303 | The hosts of the catalog | [22b](/spec/22b-hosts.md) |
| D304 | A web address as a box | [22a](/spec/22a-addresses.md): The web address part |
| D305 | The request rule | [22a](/spec/22a-addresses.md): The request rule |
| D306 | One web address box for each site | [22a](/spec/22a-addresses.md): The web address part |
| D307 | The own hosts of the Wrangler routes | [22a](/spec/22a-addresses.md): The own hosts; The address join |
| D308 | An address is approximate; the line of the host in Not known | [22a](/spec/22a-addresses.md): The address join; [22d](/spec/22d-addresses-view.md): Not known from the code |
| D309 | The addresses of the Wrangler variables | [22a](/spec/22a-addresses.md): The addresses of the Wrangler variables |
| D310 | The line from a website to its API | [22c](/spec/22c-website-api-pages.md): The line from a website to its API |
| D311 | When the line of a website is not drawn | [22c](/spec/22c-website-api-pages.md): When the line is drawn |
| D312 | The pages and routes of three frameworks as items | [22c](/spec/22c-website-api-pages.md): The pages and routes of frameworks |
| D313 | The route path as the label of a page | [22c](/spec/22c-website-api-pages.md): The route path |
| D314 | The first 30 items of the card | [22d](/spec/22d-addresses-view.md): Entry points and pages: the first 30 |
| D315 | The line of a Vercel cron to its route file | [22c](/spec/22c-website-api-pages.md): The line from a Vercel cron to its route |
| D316 | Format 4, snapshot 6, the committed map changes | [22d](/spec/22d-addresses-view.md): The committed map; The data |
| D317 | The size within 180 000 bytes | [22d](/spec/22d-addresses-view.md): The size of the style and the script |
| D318 | The speed with addresses | [22d](/spec/22d-addresses-view.md): The speed |
| D319 | The variables of an address part by the file | [22a](/spec/22a-addresses.md): The facts of a part |

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D105 | The introduction (the last file of the spec) |

# Related

- [The overview](/spec/01a-overview.md)
- [After v0](/spec/17-after-v0.md)
- [The build order](/spec/16c-build-order.md)
- [The share service: safety and own hosting](/spec/14f-share-service-safety.md)
- [The repository of ikarita: the libraries](/spec/16d-libraries.md)
