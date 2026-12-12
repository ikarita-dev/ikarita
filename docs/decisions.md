---
type: Decision Log
title: Decisions confirmed by the owner
description: Each decision the owner has confirmed during the design of ikarita, with the date. A decision is listed only after the owner said yes.
tags: [ikarita, decisions]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T07:56:44+09:00" }
---

# Confirmed decisions

| # | Date | Decision |
| --- | --- | --- |
| D1 | 2026-12-11 | The destination of this effort is a **spec** for ikarita. Building comes after. |
| D2 | 2026-12-11 | The first reader is the **owner** of the codebase. |
| D3 | 2026-12-11 | The priority is a **clear view of the current architecture**, always up to date. |
| D4 | 2026-12-11 | ikarita is **generic**. It is not built for one project. |
| D5 | 2026-12-11 | **Rust first**, with a design that lets other languages be added later. |
| D6 | 2026-12-11 | The design record lives as **local markdown** in this repository, in OKF. |
| D7 | 2026-12-11 | The **change view is in scope**: the owner wants to know where a change happened. |
| D8 | 2026-12-11 | The default comparison point for "what changed" is **the last time the owner looked**, built on the ability to compare against any point. |
| D9 | 2026-12-11 | "Where" is shown at the **module / crate level** first. Function level is later. |
| D10 | 2026-12-11 | **No update depends on agent memory.** Extracted facts update automatically on commit; a language-model explanation layer may run on demand. |
| D11 | 2026-12-11 | One view covers **one repository** (for example a Cargo workspace). Views across repositories are later. |
| D12 | 2026-12-11 | Two viewing places: **markdown with diagrams in the repository**, and an **interactive view**. |
| D13 | 2026-12-11 | On **`development` and `main`**, when everything is committed, the ikarita view is up to date. |
| D14 | 2026-12-11 | The view must also show **impact**: what each part affects. |
| D15 | 2026-12-11 | PR Lens, `/engineering:architecture` and Mermaid are **inspirations, not requirements**. |
| D16 | 2026-12-11 | ikarita is **open source from the start**. |
| D17 | 2026-12-11 | The first two languages are **Rust and Go**. Rails, Next.js and other stacks are not a target for now. This sharpens D5. |
| D18 | 2026-12-11 | **No manual setup for each repository.** The tool finds the structure itself. |
| D19 | 2026-12-11 | In **v0** the reader is **a developer**. This keeps D2 simple. |
| D20 | 2026-12-11 | ikarita is a framework or skill that **keeps improving** over time. |
| D21 | 2026-12-11 | **After v0, the goal** is to keep the depth for the developer and also serve people who work in software but do not write code daily, such as product managers. The regular vibe coder comes later still. |
| D22 | 2026-12-11 | The interactive view is **shareable with a team by a web link**. The owner can host it under `mobayilo.com` or under a new domain. |
| D23 | 2026-12-11 | In v0, sharing is a **read-only link**: the team member sees the same view at the same part. Comments and live collaboration come later. |
| D24 | 2026-12-11 | ikarita is built as a **new core**. It is not a fork of an existing tool, and it does not run an existing tool as its engine. |
| D25 | 2026-12-11 | v0 stands only on the **cheap and exact extraction layer**: `cargo metadata`, `go list`, a parse of the source, and the Wrangler configuration. The costly layer (rust-analyzer, rustdoc JSON, call graphs) is not in v0; the design keeps a place for it later. |
| D26 | 2026-12-11 | ikarita **draws its own views**. It does not produce a model for another viewer. The markdown view uses Mermaid, because GitHub draws only Mermaid. |
| D27 | 2026-12-11 | ikarita has **its own model** of parts and relations. Export to other tools is later than v0. |
| D28 | 2026-12-11 | In v0, each part and each relation in a view **links to its place in the code**. |
| D29 | 2026-12-11 | The **flow view** (numbered steps of one request through the parts) is a goal **after v0**. v0 shows the structure, with groups and a shape for each kind of part. (D37 moved groups to later.) |
| D30 | 2026-12-11 | **"archiframe" is a working name.** The owner may replace it with a name that is easier to understand. The design does not put the name into things that are hard to change. |
| D31 | 2026-12-11 | The map is a **tree of parts**. Level 1 shows crates, Go modules and data stores. Inside a crate are its Rust modules, as deep as the code goes. Inside a Go module are its Go packages, as one flat list; each box shows the short path inside the Go module, for example `internal/api`. The reader opens a part to see the parts inside it. |
| D32 | 2026-12-11 | ikarita has two words of its own, **part** and **kind**. Each box shows the word of its language: crate, module, Go module, Go package. |
| D33 | 2026-12-11 | **Parts in v0**: crate, Rust module, Go module, Go package, and each data store in the Wrangler configuration. Entry points and pages are **not boxes**: they are lists on the part that owns them, with a badge for each interface type. External services are later. |
| D34 | 2026-12-11 | Each part has a **stable name** made from its kind and its path in the code. In v0 a renamed part shows as one part removed and one part added. |
| D35 | 2026-12-11 | **Not parts**: third-party crates and Go modules (the important ones are a tag on the part), tests, examples, benchmarks, build scripts, and environments. |
| D36 | 2026-12-11 | The label of a crate or a Go package says its **output**: a library, a binary, a Worker or a desktop app. |
| D37 | 2026-12-11 | **Groups are not in v0.** A group is a set of parts with a name that is not in the code; a person or a language model chooses the name. A part that contains parts is not a group. This changes D29. |
| D38 | 2026-12-11 | v0 has **three views of one map**: the structure view, the change view and the impact view. A part stays in the same place in all three. "What each part does" is text on the part. |
| D39 | 2026-12-11 | **Views for later**: the flow view (D29), the data view and the deployment view. |
| D40 | 2026-12-11 | The **interactive page** has all three views. The **markdown** has the structure view, and for each part a small picture of its neighbours. The change view is not in the committed markdown. |
| D41 | 2026-12-11 | Each part with parts inside has **its own picture**. "Open" goes to that picture, and a path at the top goes back. The markdown has one page for each such part. |
| D42 | 2026-12-11 | The reader **starts at level 1**. A level with only one code part opens that part automatically. |
| D43 | 2026-12-11 | A selected part shows a **card**: name, kind, output, what it does, tags, entry points and pages, what it uses and what uses it, and the link to its code. The markdown has the same items for each part. |
| D44 | 2026-12-11 | In the change view, a part has the "changed" colour when **a part inside it changed**. |
| D45 | 2026-12-11 | v0 has **one relation, "A uses B"**. It comes from a Cargo dependency, a Go import, a `use` line or a path in Rust code, or a binding name in the code. Calls over the network, SQL tables and calls through a trait are not relations in v0. |
| D46 | 2026-12-11 | The map **says what it did not look for**, for example "calls over the network are not shown". |
| D47 | 2026-12-11 | The impact view shows **both directions** for the selected part, each with its own name and colour: "used by" and "uses". |
| D48 | 2026-12-11 | An **exact relation is a solid line**, an **approximate relation is a dashed line**, and the card says how each relation was found. No relation in v0 comes from a language model. |
| D49 | 2026-12-11 | The impact view shows **direct** parts in a strong colour and **indirect** parts in a light colour. The markdown shows the direct parts, with the number of indirect parts. |
| D50 | 2026-12-11 | A relation between two parts inside **shows on the parts that contain them**. |
| D51 | 2026-12-11 | The change view also marks the parts that **"may be affected"**: a part that directly uses a changed part, and a data store that a changed part uses. |
| D52 | 2026-12-12 | In v0, the **description of a part is its doc comment in the code**. A part without one says "no description in the code", and the map shows the number of such parts. A data store is described by its facts. |
| D53 | 2026-12-12 | The card shows **when the description last changed** and how many commits changed the part after that. In the change view, a changed part whose description did not change has the mark "description not updated". |
| D54 | 2026-12-12 | **No text from a language model goes directly into the map in v0.** An agent writes or corrects the doc comment in the code, through a normal commit. This sharpens D10. |
| D55 | 2026-12-12 | v0 ships **one command-line tool and one small skill**. The tool does all exact work, with no language model. The skill has no logic of its own: it tells an agent how to use the tool. This sharpens D20. |
| D56 | 2026-12-12 | The tool is written in **Rust**. It gets the exact facts of a Go repository from the `go` command. |
| D57 | 2026-12-12 | The first commands are **`map`** (writes the map), **`check`** (fails when the committed map is not the map that the code gives) and **`open`** (opens the interactive view). There is **no configuration file**. Each command can print JSON. There is no MCP server in v0. |
| D58 | 2026-12-12 | In v0 the **skill does two jobs**: it tells an agent to read the map before it changes code, and to write a doc comment where the map says "no description in the code". |
| D59 | 2026-12-12 | The tool is **one binary with no runtime**. It needs the `cargo` command for a Rust repository and the `go` command for a Go repository. When one is missing, it stops with a clear message and writes **no partial map**. It **never builds the code and never uses the network**. |
| D60 | 2026-12-12 | **The binary contains the skill text.** The command `skill` installs it for the developer, one time, not for each repository. |
| D61 | 2026-12-12 | `open` writes the interactive view as **one page that contains everything** and opens it in the browser. There is no server process and no account. |
| D62 | 2026-12-12 | **The name of the product is "ikarita"**, the Kinyarwanda word for "map". It replaces the working name "archiframe" (D30). The command and the crate have the name `ikarita`. The GitHub organisation is `ikarita-dev`. |
| D63 | 2026-12-12 | All things in the repository have the double licence **`MIT OR Apache-2.0`**: the tool, the skill text and the design record. |
| D64 | 2026-12-12 | **The map of a repository belongs to the owner of that repository.** The licence of ikarita does not apply to it. The tool writes the licence notice of its own script into the page, as one comment line. |
| D65 | 2026-12-12 | **A contributor gives their work under the same licence.** There is no separate agreement to sign. |
| D66 | 2026-12-12 | The markdown map is **committed in the same branch as the code**. The map in a commit is the map of the code in that commit. |
| D67 | 2026-12-12 | **A git hook runs `map` at each commit and at each local merge**, and adds the new map to that same commit. This is the normal path. |
| D68 | 2026-12-12 | **CI runs `check` at each push and each pull request.** It is red when the map is old. CI does not repair the map. The repair is `ikarita map` and one commit. |
| D69 | 2026-12-12 | **The committed map depends only on the code of the commit.** The date when a description last changed, the number of commits after that date (D53) and the "last looked" marker (D8) are only in the interactive page. |
| D70 | 2026-12-12 | **Setup with no step to remember.** The first `map` in a repository writes the map folder, installs the git hook and writes the CI job file for GitHub Actions, and says what it did. In each other clone, the first run of any command installs the hook. The tool keeps the hooks that a repository already has. |
| D71 | 2026-12-12 | The map is in the folder **`docs/ikarita/`**, and the tool owns this folder completely: each file says that ikarita made it, and the tool deletes the page of a part that no longer exists. |
| D72 | 2026-12-12 | **No person solves a conflict in the map folder by hand.** With the hook, git reports no conflict there: at a merge the tool makes the map again from the merged code. With no hook, the repair is `ikarita map` and a commit. The files are written to make conflicts rare. |
| D73 | 2026-12-12 | **The hook never stops a commit.** When it cannot make the map, it prints one clear line and lets the commit pass with the old map. |
| D74 | 2026-12-12 | The code that reads one type of thing in a repository is a **reader**. v0 has three readers: Rust, Go and Wrangler. |
| D75 | 2026-12-12 | In v0 **a reader is Rust code inside the one binary**. The tool runs no outside program as a reader. |
| D76 | 2026-12-12 | **A reader gives facts only.** It never draws, writes a file, reads git, or decides how the map looks. The core does all of that. |
| D77 | 2026-12-12 | **Each reader comes with small example repositories and the expected map for each.** The tests compare them. |
| D78 | 2026-12-12 | **A reader can give a relation to a part of a different reader.** The core joins the two by a name that they share. |
| D79 | 2026-12-12 | **The entry-point patterns of a framework are separate small units inside a reader**, and each pattern has its own example. |
| D80 | 2026-12-12 | A shared link opens a **fixed snapshot**: exactly what the developer saw at that moment. It never changes afterwards. For the change view, the snapshot holds the two commits that the developer compared; the "last looked" marker of the team member is not used. |
| D81 | 2026-12-12 | **The position is in the link.** The position is the view, the open part and the selected part. The address changes while the reader moves. The position has the same text in the local page and in the shared page. The local page has a control "copy position", and `ikarita share <position>` makes a link that opens there. |
| D82 | 2026-12-12 | v0 has **two ways to share**. The file: `open` can write the page to a file, and the developer puts it on a host or sends it. The link: `ikarita share` sends the map to the share service and prints a short link. |
| D83 | 2026-12-12 | **The share service cannot read the map.** The tool locks (encrypts) the map data on the developer's computer, with a new key for each share. The key is only in the part of the link after `#`, which a browser never sends to a server. The service stores only locked data. There is no account in v0. Each person who has the complete link can open the map. |
| D84 | 2026-12-12 | `share` sends **only the map data, not a page**. The service gives the view, which is the same code as the view in the local page. Each share records the version of the tool, and the service keeps the view of each released version. `share` and `unshare` are the only commands that use the network. `share` prints the address and the size of what it sent. |
| D85 | 2026-12-12 | **A link stops after 30 days by default.** The developer can choose a shorter time, or a longer time up to 90 days. `ikarita unshare <link>` deletes it immediately. The tool keeps the delete key of each share on the developer's computer, outside the repository. |
| D86 | 2026-12-12 | The share service is **Rust on Cloudflare Workers with R2**. It holds only locked data, with a size limit and a limit of requests for each sender. It has **no database in v0**. |
| D87 | 2026-12-12 | The code of the share service is **in the same repository, with the same licence** (D63). A developer can send to their own service with `ikarita share --service <address>` or with an environment variable. |
| D88 | 2026-12-12 | The links are under **`ikarita.dev`**, in the form `https://ikarita.dev/s/<identifier>#<key and position>`. `/s/` stands for "share". The owner registers the domain before the first public link. |
| D89 | 2026-12-12 | **A shared page says what it is.** One line shows the commit, the date of the snapshot and the date when the link stops. It also says when the snapshot includes changes that are not committed. The age of a description (D53) is shown as it was at the moment of the snapshot. `share` sends what `open` shows at that moment. |
| D90 | 2026-12-12 | **The private link for a company team is after v0.** Only the signed-in members of one team can open such a link. In v0 a company can host its own share service behind its own sign-in, or put the file on an internal host. The design keeps the door open: each share is one item with its own identifier, and the form of the link does not change. |
| D91 | 2026-12-12 | The interactive page is **drawn by ikarita itself**: shapes (SVG), text and style, with a small script and no outside library. The tool calculates the place of each part and the route of each line. The script in the page only shows them and answers the reader. If a library becomes necessary, it is a library of ikarita. This completes D26. |
| D92 | 2026-12-12 | **The parts of a level are in rows, and the same map always gives the same picture.** A part is above the parts that it uses. The data stores are in the last row. The related outside parts are above and below the level. A removed part has a place of its own after the other parts, so no other part moves (D38). The lines go through the space between the boxes. |
| D93 | 2026-12-12 | **One form of line: the quiet line.** A relation is a thin line with an arrow head at the used part. It has the accent colour of the ground: the green `#22c55e` on ink. A line at rest has a lower strength, about 55 %. The lines of the part under the pointer and of the selected part have the full strength. The reader does not choose between forms of lines. |
| D94 | 2026-12-12 | **The reader always sees where they are.** A tree of all parts is at the left. A path at the top names the open part and the parts that contain it, and each name is a link. There is no "Back" button; the Escape key goes up one level. The map and the tree mark each other: the pointer on a box marks its row, and the pointer on a row marks its box and its lines. |
| D95 | 2026-12-12 | **The open part stays visible on top of its level**, as the parent of the parts inside it. A frame goes around the parts of the level, and the box of the open part is at the top left of the frame, with the same content as on the level above. The related outside parts are outside the frame. |
| D96 | 2026-12-12 | **The card lies over the right side of the map** when a part is selected (D43). The parts do not move when the card opens or closes. |
| D97 | 2026-12-12 | **The page has two grounds: ink and paper.** The colours come from the palette of the owner. Ink is dark, with the Tokyo Night colours, and it is the default. Paper is light. A ground changes the colours only. The browser keeps the choice of the reader. |
| D98 | 2026-12-12 | **The look of the page:** square corners, thin borders, no shadows and no gradients for the bars, the buttons, the tree and the card; a monospace font for the interface. The shape of a box says the kind of the part (D29). The page names the font Inconsolata and uses the monospace font of the computer when that font is not installed. No font file is inside the page. |
| D99 | 2026-12-12 | **A mark is never a colour only.** Each mark has a colour, a sign and a word: new (green), changed (amber), removed (red, dashed border), may be affected (purple, dotted border), used by (teal) and uses (pink). A new line and a removed line carry their sign. The change view starts with the number of parts for each mark. |
| D100 | 2026-12-12 | In the committed map, **the page of a level always has the list of its parts by row, and it has the Mermaid picture only when the level is small.** The spec gives the limit. The small picture of the neighbours of each part (D40) stays. |
| D101 | 2026-12-12 | **Each page of `docs/ikarita/` starts with a small header** in the Open Knowledge Format: `type`, `title` and `description`. It has no date, because the committed map depends only on the code (D69). The first page of the folder is `README.md`. |
| D102 | 2026-12-13 | **The card can become large.** A button in the top-right corner of the card makes the card cover the stage, which is the area of the map. The tree stays. The content is in the centre, at most 1440 points wide, in two columns. The same button, or the Escape key, makes the card small again. While the card is large, a click on a related part or on a row of the tree shows that part in the large card. The size of the card is not part of the position (D81). |
| D103 | 2026-12-13 | **Each page has the same three areas:** the bar at the top, the aside at the left for the navigation of that page, and the stage for the content. The name "ikarita" is always at the left end of the bar, and the switch of the ground is always at the right end. Only the middle of the bar and the content of the aside and of the stage change from page to page. |
| D104 | 2026-12-13 | **A click on "ikarita" goes home.** Home is level 1 of the map, in the structure view, with no part selected. |
| D105 | 2026-12-13 | **The spec is several files in `docs/spec/`**, with numbers for the reading order, each of type `Spec`. The spec contains each value itself, because a builder has no other document. The order is: the overview; the model; the reader boundary and the example repositories; the Rust reader; the Go reader; the Wrangler reader; the core; the places; the committed map; the commands; freshness; the interactive page; the change view; sharing; the skill; the repository of ikarita; after v0; coverage. The build order puts `map` and `check` first and the share service last. |
| D106 | 2026-12-13 | **The entry-point patterns of v0.** Rust: Axum routes, Worker handlers, rmcp tools, clap derive commands, Tauri commands, and Askama templates as pages. Go: `net/http` and chi routes, and cobra commands. UTCP has no fixed pattern, so v0 has no pattern for it, and the map says so (D46). A pattern for each other framework is a later contribution (D79). |
| D107 | 2026-12-13 | **Named as after v0:** a search in the tree, the mark "may be affected" in the tree, a layout for a narrow window, the font file inside the page, a hook after a rebase, and a CI job file for hosts other than GitHub. The interactive page of v0 is the page that the owner accepted in the prototype. |
| D108 | 2026-12-13 | **v0 supports macOS and Linux.** Windows is after v0. A developer installs the tool with `cargo install ikarita`, or takes a binary from GitHub Releases. Homebrew is after v0. |
| D109 | 2026-12-13 | **The automatic open applies only at the start and at home.** Home is where the page starts: level 1 in the structure view with no part selected, and, when level 1 has only one code part, with that part open. The path, the tree and the Escape key can still show level 1. This sharpens D42 and D104. |
| D110 | 2026-12-13 | **The committed map has one page for each part**, also for a part with no parts inside. This sharpens D41 and D43. |
| D111 | 2026-12-13 | **Two more interface types: Worker and Desktop.** "Worker" is for the handlers `fetch`, `scheduled` and `queue` of a Cloudflare Worker. "Desktop" is for a command that the window of a desktop app calls, for example a Tauri command. The interface types are then REST, MCP, UTCP, CLI, Worker and Desktop. |
| D112 | 2026-12-13 | **The description of a Go module is the doc comment of the package in its root folder.** If no package is there, the part says "no description in the code", as each other part does (D52). The skill tells an agent to add a `doc.go` file there (D58). |
| D113 | 2026-12-13 | **The order of the items in the page of a part** in `docs/ikarita/`: the header (`type`, `title`, `description`, and one key that says that ikarita made the page and gives the version of the format); the path, as links; the facts (kind, output, code, tags); what it does; the entry points and pages; "Uses", then "Used by", each with the number of indirect parts; the picture of the neighbours; the inside, with the picture when it is small and then the list of the parts by row. |
| D114 | 2026-12-13 | **One limit applies to each Mermaid picture of the committed map**: the picture of a level, of the inside of a part, and of the neighbours of a part. A picture above the limit is not drawn; the lists always carry the facts. The first value is at most 12 boxes and at most 24 lines; the spec fixes the number after a test. This changes D100, which kept the picture of the neighbours in each case. |
| D115 | 2026-12-13 | **The colours of the marks and the strength of a line are the values of the accepted prototype.** A line at rest has the strength 0.55 on both grounds. On ink and on paper: new `#9ece6a` and `#4e6832`; changed `#e0af68` and `#7e590d`; removed `#f7768e` and `#b81d45`; may be affected `#bb9af7` and `#7a3fbf`; used by `#7dcfff` and `#016675`; uses `#ff77c6` and `#b02a6b`; the line (the accent) `#22c55e` and `#2e7de9`. |
| D116 | 2026-12-13 | **The name of a data store is the name of the resource in the Wrangler configuration**: the database name, the bucket name, the queue name, or the class name of a Durable Object. A KV namespace has no name there, so it takes the name of its binding. Two Workers that bind the same resource show one part. |
| D117 | 2026-12-13 | **The description of a crate on the box is the `description` of `Cargo.toml`.** If there is none, the box shows the first sentence of the doc comment of the root file. The card shows both. |
| D118 | 2026-12-13 | **A Rust module written inside a file is a part**, the same as a module in its own file. A module only for tests is not a part (D35). |
| D119 | 2026-12-13 | **No file of the code of ikarita has more than 350 lines.** An exception, up to 600 lines, is permitted only when it is clearly the best for the code. |
| D120 | 2026-12-13 | **At a local merge, and at one `git cherry-pick` or one `git revert`, the hook replaces the commit that git just made** with the same commit plus the new map: the same parents, the same message, and a signature again when the first commit had one. It prints one line with the old and the new commit. It never does this during a rebase or a sequence of commits. Reason: git writes the tree of a merge commit before a hook can add the map, and a cherry-pick or a revert runs no `pre-commit` hook. This completes D67. |
| D121 | 2026-12-13 | **When a repository sends git to its own folder of hooks (`core.hooksPath`, for example a hook manager), the tool writes no hook there.** Each command in that repository checks that the hooks of the repository call `ikarita hook`. When they do not, it prints a warning with the exact line to add, at each run, until they do. The skill tells an agent to add that line through a normal commit that a person reviews. CI still guards `development` and `main`. This sharpens D70: the hook must be used, because it is the normal path that keeps the map current. |
| D122 | 2026-12-13 | **One case still gives a conflict in `docs/ikarita/`**: one branch removed a part and the other branch changed the same part. The repair is `ikarita map` and then `git commit`. Nobody edits the map by hand. This sharpens D72. |

# Notes

- D120–D122 are decisions of the owner on 2026-12-13, after real runs of
  git that a worker made for the spec. D120 and D121 follow the lead's
  recommendation. For D121 the owner added that the hook of ikarita must
  be used, because it is the one way that keeps the architecture current;
  so the warning repeats until the hooks call the tool. D122 states the one
  case where D72 is not true as written.
- D119 is a rule of the owner on 2026-12-13 for the code of ikarita. The
  lead agent applies the same limit to the files of the spec.
- D111–D118 are decisions of the owner in the second round of the spec
  session on 2026-12-13, on the advice of the lead agent as CTO. They are
  rules that the tickets left for the spec, or that no ticket gave. D114
  changes D100: a part that many parts use gives a picture of the
  neighbours that is too wide, for the same reason as a large level.
- D105–D110 are decisions of the owner at the start of the spec session on
  2026-12-13, on the advice of the lead agent as CTO. They are the two
  open items of the [Wayfinder map](/wayfinder/map.md): the cut for v0
  (D106–D108) and the shape of the spec (D105). D109 solves a disagreement
  between D42 and D104: if the automatic open always applied, a reader of
  a repository with one crate could never see level 1. D110 records the
  form that ticket 10 and the accepted prototype already have.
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
- D74–D79 come from
  [How does a contributor add a language?](/wayfinder/tickets/13-how-does-a-contributor-add-a-language.md).
  The list of the facts that a reader gives is on that ticket.
- D102–D104 come from the same ticket,
  [What does the map look like?](/wayfinder/tickets/14-what-does-the-map-look-like.md),
  after one more round of the prototype on 2026-12-13. They are requests
  of the owner: a card with more room to read, one consistent bar on each
  page, and a way home.
- D91–D101 come from
  [What does the map look like?](/wayfinder/tickets/14-what-does-the-map-look-like.md),
  a prototype ticket. D91 completes D26 and answers the question that
  D15 left open: no outside tool is behind the interactive page. D93,
  D94 and D95 follow the words of the owner during the rounds of the
  prototype. D100 narrows D26: the committed map does not always have
  a Mermaid picture of a level. The exact colour of each mark is for
  the spec.
- D80–D90 come from
  [How is a view shared with a team?](/wayfinder/tickets/15-how-is-a-view-shared-with-a-team.md).
  D84 narrows D59: `share` and `unshare` are the only commands that use
  the network. D88 chooses the domain that D22 left open. D90 is the
  owner's wish for a private link for developer teams in companies. The
  owner registered `ikarita.dev` on 2026-12-12.
- D66–D73 come from
  [How is freshness enforced?](/wayfinder/tickets/10-how-is-freshness-enforced.md).
  The base is the owner's idea: the tool updates the map at each commit.
  D69 makes D53 narrower: the age of a description is only in the
  interactive page. D70 and D71 put the name of the product in a third
  place, the CI job file; ticket 11 named two places.
- D63–D65 come from
  [Which licence?](/wayfinder/tickets/12-which-licence.md).
- D62 is a decision of the owner on 2026-12-12, after a check of the names
  "virunga", "karisimbi" and "ikarita". On that day the crate name `ikarita`
  was free on crates.io, npm, PyPI and Homebrew, the GitHub organisation
  `ikarita-dev` was free, and the domain `ikarita.dev` was not registered.
  A different, small project has the GitHub organisation `ikarita`. Nothing
  is registered yet: the owner registers the names. The rows above D62 were
  written with the working name "archiframe" and now show the new name. The
  rule of D30 stays: the code defines the name in one place.
- D55–D61 come from
  [What form does the tool take?](/wayfinder/tickets/11-what-form-does-the-tool-take.md).
  The other forms that were compared are on that ticket. D57 names the
  command `check` before ticket 10 decides if the map is committed, so
  ticket 10 can change it.
- D52–D54 come from
  [Who writes what each part does?](/wayfinder/tickets/09-who-writes-what-each-part-does.md).
- D45–D51 come from
  [What does impact mean?](/wayfinder/tickets/08-what-does-impact-mean.md).
  The limits of v0 are on that ticket.
- D38–D44 come from
  [Which views does v0 show?](/wayfinder/tickets/07-which-views-does-v0-show.md).
- D30 is a remark of the owner during the session of
  [What is a part on the map?](/wayfinder/tickets/06-what-is-a-part-on-the-map.md).
  D31–D37 come from that ticket. The words are in the
  [Glossary](/glossary.md).
- D31 first said that a Go package shows its name only. The owner changed
  it the same day to the short path, because each command in Go is a
  package with the name `main`.
- D37 first left the meaning of "group" open. The owner confirmed the
  definition the same day, during the ticket on the views.
- D37 changes D29: the owner said that the idea of a group is not yet clear,
  and that it can confuse in v0.
- D28 and D29 follow an example picture from the owner: a sequence view in
  the style of LikeC4. It is an example of the result, not a requirement to
  use a tool (see D15).

# Related

- [Brief](/brief.md)
- [Wayfinder map](/wayfinder/map.md)
- [Glossary](/glossary.md)
