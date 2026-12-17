---
type: Decision Log
title: Decisions confirmed by the owner
description: Each decision the owner has confirmed during the design of ikarita, with the date. A decision is listed only after the owner said yes.
tags: [ikarita, decisions]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-17T13:07:28+09:00" }
verified: { by: "human:adusingi", at: "2026-12-13T10:29:16+09:00" }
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
| D123 | 2026-12-13 | **The Mermaid limit** (the number of D114): a picture of a level or of the inside of a part is drawn only when it has at most 10 boxes, at most 20 lines and at most 5 boxes in one rank; the picture of the neighbours only when at most 5 parts use the part and it uses at most 5 parts. Measured with Mermaid 11 at a page width of 830 and 1012 points; text of 10 points or more reads well. |
| D124 | 2026-12-13 | **A Rust module is a test module only by `#[cfg(test)]`** (a `cfg` that needs `test`). A module named `tests` without it is a normal part. |
| D125 | 2026-12-13 | **The tags of the Rust reader come from a fixed list**: `actix-web`, `askama`, `axum`, `clap`, `diesel`, `reqwest`, `rmcp`, `rocket`, `rusqlite`, `sea-orm`, `sqlx`, `tauri`, `tonic`, `worker`. A general helper such as `serde` or `tokio` is not a tag. A tag is on a crate or on a Go package only. |
| D126 | 2026-12-13 | **What makes a part "changed"**: a change in a file of the part: its source files, its manifest and the other files in its folder. Markdown files, lock files, hidden files and folders, tests, examples, benchmarks, build scripts, `docs/ikarita/` and the CI job file never count. |
| D127 | 2026-12-13 | **A file with a syntax error does not stop the tool.** The map shows what the tool can read and names the file under "files with a syntax error". The tool still finds the modules that a broken Rust file declares. A broken `Cargo.toml`, `go.mod` or Wrangler file stops the tool. |
| D128 | 2026-12-13 | **The output of a crate**: a Worker is a `cdylib` library with a dependency on `worker`; a desktop app is a binary with a dependency on `tauri`. A Worker does not also say "library", and a desktop app does not also say "binary". |
| D129 | 2026-12-13 | **`worker::Router` routes are not in v0.** The Worker handlers of D106 are the `#[event]` handlers `fetch`, `scheduled` and `queue`. |
| D130 | 2026-12-13 | **The modules of a crate have one name space**, `module:<crate>::<path>`. The name of a target is in a stable name only when two different modules would get the same name. |
| D131 | 2026-12-13 | **The label of the root package of a Go module is `.`.** |
| D132 | 2026-12-13 | **A Rust relation goes to the deepest module that the text names.** A re-export is not followed. A part and a part inside it or around it have no relation. |
| D133 | 2026-12-13 | **Data stores, completing D116**: two different resources with the same binding name (two KV namespaces, or one Durable Object class name in two Workers) are two parts, each with the folder of its Wrangler file in its stable name, for example `kv:CACHE@workers/a`. A database that only an environment names is a fact of the main data store, unless a different Worker declares it at its top level. Database ids are not shown. |
| D134 | 2026-12-13 | **A Wrangler file with a field of a wrong type stops the tool**, as a broken manifest. When a folder has two Wrangler files, the tool reads one (`wrangler.json`, then `wrangler.jsonc`, then `wrangler.toml`) and names the other. |
| D135 | 2026-12-13 | **No part moves between the three views of one page.** The rows and the order of the parts of now come only from what exists now. A removed part of an open part stays inside its frame, in rows after the data stores. A different compared point can change the height of the frame, never the row or the order of a part. |
| D136 | 2026-12-13 | **A binding name in the code goes to the Wrangler file of the Worker that runs that code**: the crate itself, or each Worker crate that uses it through Cargo dependencies. When no Worker uses the code, it goes to each data store with that binding name. The relation is exact (D45). |
| D137 | 2026-12-13 | **The Go reader uses one fixed system** (`GOOS=linux`, `GOARCH=amd64`), so that the map is the same on each computer. Files for other systems belong to the package, but their imports are not relations, and the map says so. |
| D138 | 2026-12-13 | **A second `open` at the same commit compares with the look before**, so the marks of new work stay. `--since HEAD` shows only the changes that are not committed. `open --out` and `share` record no look. |
| D139 | 2026-12-13 | **A part is also "changed" when a field that its box shows is different**: the label, the outputs, the tags, the facts, the description, the entry points or the pages. |
| D140 | 2026-12-13 | **The script in the page calculates the impact view** with one walk on the lines of the level. This is the one calculation of the script besides drawing (D91: it answers the reader). Ahead of time, the page of a large repository would be twice as large. |
| D141 | 2026-12-13 | **Dates on the page are the author date of the commit, in UTC, as `YYYY-MM-DD`.** |
| D142 | 2026-12-13 | **The limits of the share service**: at most 2 MiB of locked data for one share; at most 5 new shares and deletes per minute for one sender, 120 reads per minute, and 300 new shares per minute in one location. A shared page needs Chrome or Edge 103, Firefox 113 or Safari 16.4, or later. |
| D143 | 2026-12-13 | **A company that hosts its own share service behind its own sign-in leaves the upload and the delete open to its own network**, because the tool sends no sign-in. The pages and the reads can be behind the sign-in. |
| D144 | 2026-12-13 | **The home page `https://ikarita.dev/` in v0 is one plain page**: what ikarita is, how to install it, the privacy points, how long a link lives, an address to report abuse, and a link to the repository. |
| D145 | 2026-12-13 | **The quiet lines of the change view and the impact view**: in the change view, a line that did not change has the strength 0.32; in the impact view, a line that is not related to the selected part has 0.2, as in the accepted prototype. The lines of the selected part and of the part under the pointer have the accent colour at full strength. |
| D146 | 2026-12-13 | **Links to the code go to GitHub only in v0**, when the commit is on a branch of `origin` and the file has no change that is not committed. Else the card shows the path and the line as text. A shared snapshot holds the GitHub address of the repository (owner and name), and nothing else of the remote. |
| D147 | 2026-12-13 | **Words of the interface**: "Size of the picture" (not "zoom"), "Smaller", "Larger", "Show the complete level"; the tooltip of "ikarita" is "Home: level 1 of the map"; the card of a crate says "From Cargo.toml" and "From the doc comment". |
| D148 | 2026-12-13 | **The name "ikarita" is also in the header keys of the pages, the merge setting, the HTTP headers of the share service, the variable `IKARITA_SHARE_SERVICE`, the folder `<git dir>/ikarita/` and the mark of the skill.** Each comes from the one definition of the name in the code (D30, D62). |
| D149 | 2026-12-13 | **The skill is installed in `~/.claude/skills/ikarita/`** (when `~/.claude` exists) **and in `~/.agents/skills/ikarita/`**, which other agent tools read. The skill adds a `doc.go` to a Go module only when its root folder has no Go file, and the agent then runs `go build .`. |
| D150 | 2026-12-13 | **The file names of the committed map stay readable**, for example `crate/shop-api/routes/orders.md`; only special characters are escaped. A file that ikarita did not make in `docs/ikarita/` makes `check` fail, and the tool never deletes it. |
| D151 | 2026-12-13 | **ikarita maps its own repository**, from the first build step where `map` works, with the hook and the check in CI. |
| D152 | 2026-12-13 | **The build order has 21 steps**, each with its checks, and **one crate for each reader**. The published crates have names that start with `ikarita-`. |
| D153 | 2026-12-13 | **The made-up changes of `example-fleet-before`**: a new crate `fleet-simulator`, a removed crate `fleet-legacy-import`, the changed crates `fleet-billing`, `fleet-routing` and `fleet-api`, and the changed data store `kv:SESSIONS` (a staging environment). |
| D154 | 2026-12-13 | **The README of the map records the version of the tool** (`x-ikarita-version`), so that an older tool does not write over a map of a newer tool. A newer tool raises the version. |
| D155 | 2026-12-13 | **The CI job installs ikarita with `cargo install --locked`** and a cache, in exactly the version of the map. |
| D156 | 2026-12-14 | **The memory of the tool on macOS with a hostile repository is a known limit for now.** Before the share service is built (milestone M4), **the readers parse the Rust and Go files in a child process**, so that the system takes all the memory back when the child ends. |
| D157 | 2026-12-13 | **A version of the tool can have a pre-release part**, as SemVer 2.0 gives it: MAJOR.MINOR.PATCH with an optional -<pre-release> (for example 0.1.0-alpha.1) and an optional +<build> that has no effect on the order. The tool compares two versions by the rules of SemVer 2.0 §11, so a pre-release is lower than its release. The rule of D154 (an older tool does not write over the map of a newer tool) uses this order. |
| D158 | 2026-12-14 | **The release publishes to crates.io with Trusted Publishing**: the release workflow gets a short-lived token from GitHub OIDC (`permissions: id-token: write`, the action `rust-lang/crates-io-auth-action` pinned by its full commit hash). No secret token of crates.io is stored: `CARGO_REGISTRY_TOKEN` is not in the plan. |
| D159 | 2026-12-14 | **The page of the crate `ikarita` on crates.io is `crates-io.md`**: the body of `README.md` with no front matter, because crates.io shows a front matter as a large heading. The package names it with `readme`. The check `cargo xtask readme` fails when it is not exactly `README.md` without its front matter, and `cargo xtask readme --write` writes it. `crates-io.md` has no OKF front matter. |
| D160 | 2026-12-15 | **A replaced commit copies the committer of the commit that it replaces**: the hook gives `git commit-tree` the committer name, e-mail and date of the old commit, as it gives the author. So the new commit differs from the old one only in its tree and its signature, and the result does not depend on how long the map takes or on an identity of the hook. When git cannot write the commit again in that way, the hook does not replace it. This completes D120. |
| D161 | 2026-12-15 | **A build from source is not a release build.** The build script of the package `ikarita` marks a release build when the folder of the package has `Cargo.toml.orig` (cargo writes it into each package; git never tracks it, `cargo xtask mark`) or when `IKARITA_RELEASE_VERSION` is the version of the package (the release workflow). A build from source writes no CI job file, never raises the version of a map, and gives a new map its version with the build part `+source`. The first release build that runs on a map with that mark gives it its own version and writes the CI job file as the first map does, when no file has its path. The tests make the binary act as a release build with `IKARITA_TEST_RELEASE_BUILD=1`. |
| D162 | 2026-12-15 | **The limits of the page are set again after the full page exists (slice 17c)**: the page of `example-fleet` is at most 450 KB and the script (the style and the script together, as 12g measures them, with no minification) at most 150 KB; the speed limits do not change. The fields that the page never reads are removed from the snapshot (14a, "The map data in the snapshot"). |
| D163 | 2026-12-15 | **The parse in a child process is step 22 of the build**, after step 18 and before step 19 (the share service): it amends D152, so the build order has 22 steps. **A budget of paths for each Rust file** (issue 02, option 3): over the budget, the reader keeps no more paths of that file, and the map gets an entry that says so, as for the budget of the patterns; the child process is the last safety. **When a child stops** (a crash, a stack overflow, its memory or time limit), only the files that it was parsing are lost: they get the entry `files too large or too deeply nested to read`, and the map goes on; the run never stops for one hostile file. |
| D164 | 2026-12-15 | **The share service keeps the `worker` crate, and `cargo deny` ignores one advisory, only on that path.** `worker` (every version, 0.9.0 included) always depends on `chrono`, which RustSec marks as unmaintained (RUSTSEC-2026-0543), and 16d makes each advisory fail. `deny.toml` ignores that one advisory, with its reason (chrono comes only through the `worker` crate of the share service; the service never calls it; unmaintained, not a vulnerability; review at each update of `worker`), and a `[bans]` rule denies `chrono` except through `worker`, so the ignore can never cover a new use of chrono. |
| D165 | 2026-12-16 | **The two issues before the release are settled.** **Issue 03** (a very large flat function is refused), option 1: **accept** it as a known limit, written in the README ("Known limits") and in `04a`. The parse child (D163) does not make a weaker guard safe by itself: the depth of a stack overflow differs between builds and versions of `syn`, so the map would differ between computers, and each such file would cost a crash of a child. **Issue 04** (a submodule at `Docs` in another letter case), option 2: **fix** it. The tool asks git for each gitlink at `docs` or below it in any letter case and compares it with the map folders by the folder on the disk (the same device and inode), not by the bytes (`09a`, the safety rule, step 1): on a disk that ignores the letter case, a submodule at `Docs`, checked out or not, stops `map` with `map-folder-blocked`; on a disk that keeps it, `Docs` and `docs` are two folders. |
| D166 | 2026-12-16 | **Three choices of step 20 are recorded.** (a) **The root certificates of `share` and `unshare` come from `rustls-native-certs` 0.8**, the certificates of the system, not from `rustls-platform-verifier`: on `wasm32` that crate brings `webpki-root-certs`, whose licence `CDLA-Permissive-2.0` is not in the list of 16d. (b) **The `ring` provider of rustls stays.** rustls 0.23.48 marks it as deprecated (no post-quantum key exchange); the warning is allowed in one place only, the function `tls` of `src/sharing/client.rs`. `aws-lc-rs`, the other provider, needs a large C build, for each target and at each `cargo install`. The choice is reviewed at each update of rustls. (c) **`commit` in the snapshot is `{ id }`** (D162): the row of `open` in 10d says so. |
| D167 | 2026-12-16 | **The tree follows the folders of the repository**, so that a reader recognises the folders of their own project. A part of level 1 is under a **folder row** for each folder above it that no part owns (`crates/`, `tools/`); a folder row has the folder name with a final `/` in the quiet colour and an icon of a folder (an outline, not filled), and a click opens or closes it. The crate or Go module whose folder is the root folder is **one row with the repository**; the modules of that crate are under a row of its source folder (`src/`, from the path of its root file), which is the row of that crate (a click shows it, a double click or Enter opens it, it takes its marks); a crate in a folder keeps its modules directly under its row, and a root crate with no module has no `src/` row. The Go packages of a Go module follow the folders inside it, and a folder that is a package is one row. The name of a part under a folder row does not repeat the folder (`tools/sync` under `tools/` is `sync`; the tooltip keeps the label). On each level: first the rows with rows inside, then the rows with nothing inside, each by name in byte order, then the data stores. At the start the folder rows of level 1 are open; `src/` (and the folders of a root Go module) too when level 1 has at most 5 code parts; the modules stay closed. A closed folder row shows a light mark in the change view and the impact view when a part inside has a mark; a removed part is in its folder in the change view. The folders come only from the paths of the map data (`code.path`): the map data, the boxes, the levels, the path, the position and the committed map do not change. A crate's folder is the folder above the last `src` of its root file, else the folder of that file. A chain of folder rows with one folder each is one row (`internal/plan/`). |
| D168 | 2026-12-16 | **The button "Copy position" is "Share position"**, with a share icon at its left (an inline SVG: a tray open at the top with an arrow up, thin square lines in the colour of the text). In a shared page and in a page of `open --out` it copies the complete link, as before. In a local page it copies the position, as before, and its tip says that this is not a link and gives the command that makes one: `ikarita share '<position>'`, or `ikarita share` at home. The help of `open` and `share`, the spec and the tests use the new word; the output of the commands and the JSON do not change. |
| D169 | 2026-12-16 | **The map in a frame does not make the page around it jump.** Two causes were found and fixed. (1) At the start, and at each move to home, the page wrote its address with an empty fragment (`…#`); in a frame of the same origin, Chromium and WebKit then scroll the page around the frame to the frame. In a frame, the address of home now has no `#`; in the top window it keeps its `#` (a reload still shows home and not the start position). (2) The tree showed the row of a new position with `scrollIntoView`, which also scrolls each page around a frame; only the aside scrolls now. The focus of a box after an action of the keyboard is not changed: it shows the box, as for each focus. |
| D170 | 2026-12-16 | **In a frame the map takes the wheel only after a click in it.** When the page is in a frame (`window.self !== window.top`, safe with a frame of another origin), the map is first not active: the wheel, also with Ctrl or Cmd and the pinch, does nothing on the map and is not prevented, so the page around it scrolls. A press of a pointer in the stage makes it active and keeps its own effect (it selects the box, starts a move); a press outside the stage, the loss of the focus of the frame, and Escape as its last step (after the legend, the large card, the selection and the levels) make it not active. While it is active, a border of 2 px in the accent colour lies inside the stage, on both grounds, with no text. In the top window nothing changes: the wheel moves the picture at once, with no border. The keys and the buttons do not change. In a frame a touch does not make the map active, and a move of one finger never moves the picture, so the page around it scrolls; a tap still selects, and `+`, `−` and `Fit` stay for a phone. In the top window touch does not change. |
| D171 | 2026-12-16 | **The fit counts only what the view shows, and a new view fits again while the picture is at its automatic fit.** The structure view and the impact view fit to the size of the picture less the room at the right and at the bottom that only the boxes and the frame of the change view take, so they leave no empty band. A removed part keeps its place of its own after the other parts (D92), and the boxes keep their places relative to each other in the three views (D38). While the reader has not moved or sized the picture since the last fit (wheel, move with the pointer, `+`, `−`, a move that shows a box), a change of the view and a new size of the window fit again, so the change view never hides a removed part; after a move or a size of the reader, nothing moves; `Fit` makes the picture automatic again. |
| D180 | 2026-12-16 | **The site `https://ikarita.dev/` has its own look, and it replaces the one plain page of D144.** Its pages are the home page `/`, the privacy page `/privacy`, the guide (`/guide/` and six more pages) and the pages of an error. They have one dark ground, the text font DM Sans, round corners, a bar with links and a footer, and they fit each window from 360 px. The home page shows the live map of `example-shop` (`/example`). So **D98 (the look), D103 (the three areas and the switch of the ground) and D107 (no layout for a narrow window, no font file) apply only to the pages of a map**: the local page, a shared map, a page of `open --out` and `/example`. Each page of the site works without JavaScript, except the tabs of the live map and `Copy`. |
| D181 | 2026-12-16 | **The site has two font files: DM Sans and Inconsolata, with the licence `OFL-1.1`.** They come from the origin of the site, each with its licence text next to it. This is the one exception of D63 and of the list of 16d, and only for font files of the site: no library, no crate and no page of a map gets it. |
| D182 | 2026-12-16 | **One script makes the data of the live map and each picture of the map on the site** (`tests/browser/pictures/make.js`), from real runs of the tool and a real share to the local service. After a change of the look of the map, a person runs it again and commits the result. |
| D183 | 2026-12-16 | **The page `Commands` of the guide shows the help of each command exactly as the program prints it**, and a test compares them: it fails when the help changes and the page does not. |
| D184 | 2026-12-17 | **The legend panel shows only the marks and the signs of the view.** Each entry keeps a word or a sign with its colour (D99). The heading `This map` and the list of what the map did not look for leave the panel, and the list leaves the line of facts too (D186). The words `no description in the code` of a box are an entry of the legend only when a code part of the map has no description; the entry gives the number for the map. The line of facts gives the number of the level only when it is not 0 (D52). This amends the legend panel of 12c and the line of facts of 12a. Proposed by the lead while the owner was away; the owner has not confirmed it. |
| D185 | 2026-12-17 | **The button `Legend` is always highlighted**, so that a reader finds it: when the panel is closed, its background is the colour of a chosen view tab (`--accent-fill`, text `--bg`); when the panel shows, its background is `--text`. `aria-expanded` still says if the panel shows. Proposed by the lead while the owner was away; the owner has not confirmed it. |
| D186 | 2026-12-17 | **What the map did not look for is on the card of its part and in the guide**, not on the map page as a list. An entry of `notLookedFor` with a place belongs to one code part: the part whose file it is, else the part with the deepest folder that holds the file. Its card has the section `Not looked for here` with the text and the place. An entry with no place is general: the page "Read the map" of the guide lists each general entry of the core, and a test checks it. The README page of the committed map still lists each entry (D46). Proposed by the lead while the owner was away; the owner has not confirmed it. |
| D187 | 2026-12-17 | **The impact view says its message in one sentence**, in the note under the bar, so that it covers no part of the map: for the selected part X, `▲ If you change X, <n> parts that use it may break.` (or `Nothing on the map uses X.`), then `▼ It needs <m> parts.` (or `It needs no other part on the map.`), with `1 part` in the singular. n and m are the parts of the two walks of 07d, direct and indirect. With no selected part, the note says `Select a part to see what can break if you change it.` Proposed by the lead while the owner was away; the owner has not confirmed it. |
| D188 | 2026-12-17 | **When the hooks do not run ikarita, `map` and `check` print one short line, and a new command `ikarita hooks` does the rest.** The line is `ikarita: the map does not update at each commit: the git hooks in <folder> do not run ikarita. Run "ikarita hooks" to add them.` (for a folder that `hooks` can write), or `… the git hooks of this repository do not run ikarita. Run "ikarita hooks" to see the lines to add.` (a folder inside the repository, or a hook manager). It replaces the four long warnings, one for each event, at each command. `open` and `share` still repair the setup, but print no line about the hooks: the line helps where the map is written or checked. Only `ikarita hooks` prints the exact line to add for each event (`hook-line-needed`), and exits 1 while a person must add one. It is a new command, and not a flag of `map`: `map` writes only the repository and runs at each change, `hook` is only for the scripts and never changes a hook, and the noun names what it installs, as `skill` does. This sharpens D121. Proposed by the lead while the owner was away; the owner has not confirmed it. |
| D189 | 2026-12-17 | **`ikarita hooks` writes the hooks of ikarita into a folder of `core.hooksPath` outside the worktree (for example `~/.githooks`, which all the repositories of a person use), and only when a person runs it.** No other command writes there (D121 stays). A hook that is already there is kept as in the folder of a clone: it moves to `before-ikarita/<event>` in that folder and still runs, first before a commit and after ikarita after it; nothing is deleted. The script there is the shared hook script: its part of ikarita runs only when `docs/ikarita/README.md` exists at the top of the worktree, so in each other repository, and outside git, it starts no program, writes nothing and prints nothing. A second run changes nothing. A folder inside the worktree, the folder of husky, and the script of a hook manager get no write: `hooks` prints the line to add there. Proposed by the lead while the owner was away; the owner has not confirmed it. |
| D190 | 2026-12-17 | **The hooks in a shared folder are removed by hand, as the hooks of a clone (11b, "Removing the hooks").** Delete each of the four files whose second line starts with `# Written by ikarita`, then move each `before-ikarita/<event>` back. Unlike the folder of a clone, no command writes them again: only `ikarita hooks` writes there. In a line of text, a folder of hooks in the home folder is written `~/<path>`, so the line stays short and shows no user name. Proposed by the lead while the owner was away; the owner has not confirmed it. |
| D191 | 2026-12-17 | **Only a move or a size of the reader ends the automatic fit; a move of the page itself does not.** The wheel, a pinch, a move with the pointer, `+` and `−` end it. The move that shows a box (after a fit, a new selection in the map or in the tree, or a focus of the keyboard) keeps it as it was. So after a selection moved the picture, a click on `Change`, `Structure` or `Impact` fits again, and after a move of the reader a selection does not make the picture automatic again. This changes D171, which counted the move that shows a box as a move of the reader. The position in the address has no zoom and no move, so it does not change. Proposed by the lead while the owner was away; the owner has not confirmed it. |
| D192 | 2026-12-17 | **One click on `Share` in the local page gives a link.** In a page of the mode `local`, the button of the bar is `Share` (with the same icon). A click locks the snapshot of the page in the browser with the lock of 14d (WebCrypto, the same layout `IKS1` and the same bytes as the command `share`), sends only the locked bytes to the share service, copies the link and shows when it stops. The key is only in the link after `#`; it is never sent. The page sends no request before the click, and only to its share service: `open` gets `--service <address>` and reads `IKARITA_SHARE_SERVICE`, with the checks and the normal form of `share` (14a), and writes the address only in two places of a page of the mode `local`: `connect-src <address>` in its content policy and one `<meta name="ikarita-share-service">` that the script reads, never in the snapshot (14a, rule 6). The page of `open --out` and the shared page have no `connect-src`, no service and keep `Share position` (D168); `--service` cannot go with `--out` (a usage error). With no network or an error of the service, the page shows the reason in one short line and the command `ikarita share '<position>'` (with `--service <address>` when it is not the default), as before. The help of `open` and `share` names the position as the text after `#` in the address of the map. `open` itself still uses no network: only the page does, after a click (D84 and 10a are amended). Proposed by the lead while the owner was away; the owner has not confirmed it. |
| D193 | 2026-12-17 | **The share service answers a local page, only on its two write routes.** The page of `open` is a file, so its browser sends `Origin: null` and a preflight. For `Origin: null` only, the service answers `OPTIONS` on `POST /api/v1/shares` and `DELETE /api/v1/shares/<id>` with `204`, `Access-Control-Allow-Origin: null`, the method, the headers of the API, `Access-Control-Max-Age: 600` and `Vary: Origin`, and adds `Access-Control-Allow-Origin: null` to each answer of these two routes (also an error, so that the page can read it). No other route, no read of a share and no other origin gets an answer of CORS, and no answer allows credentials. A preflight is not counted in a limit. The variable `LOCAL_PAGES` of the Worker turns this on only with the value `on`; `share-service/wrangler.toml` sets `on`, and a company service whose upload is open to its network sets another value (D143). `Origin: null` is not a guard: a page of any site can send it from a sandboxed frame, so any web page can store a locked-looking share. The guards stay the size limit, the limits of requests, the expiry and the key (14f). Proposed by the lead while the owner was away; the owner has not confirmed it. |
| D194 | 2026-12-17 | **The page keeps the delete token, never the key, and the message of `Share` can delete the link.** The page makes the delete token and sends only its SHA-256 hash, as `share` does. It keeps the token in memory for the button `Delete link` of the message, and in `localStorage` under `ikarita.shares` as a list of `{ id, service, token, expires }`; each write drops the items that stopped, and each item is checked when it is read, because another local file can write the list. A token can only delete its share, not read it. When the browser keeps nothing (a private window), the message says that only this message can delete the link. `share --list` and `unshare` do not see a share of the page, and the page does not see a share of the command. The copy is `navigator.clipboard.write` with a `ClipboardItem` whose text is a promise, called in the click itself, so that Safari and Firefox keep the activation of the click while the page waits; else `writeText`; when the browser does not copy, the link is in a selected read-only field. The message says `Link copied.`, the time when the link stops (UTC, to the minute), and has the buttons `Delete link` and `Close`; it does not hide by itself. Proposed by the lead while the owner was away; the owner has not confirmed it. |
| D195 | 2026-12-17 | **The limit of the style and the script of the page is 170 KB (170000 bytes), not 150 KB** (it amends D162). The button `Share` adds about 12 KB (the lock, the request, the copy, the kept token, the message and its style): the page went from 148422 to 161088 bytes. Its code runs only after a click, so the first picture and its limit of 300 ms do not change. The rest leaves room for the other work of 0.1.0-alpha.4 without a new decision. The limit of the page of `example-fleet` (450 KB) does not change. The view of the service holds the same script (D84); there the button `Share` is not active. Decided by the lead for task 2 of 0.1.0-alpha.4; proposed by the lead while the owner was away; the owner has not confirmed it. |
| D200 | 2026-12-17 | **The CI tests both real hook managers, and the tests optimize the parse of Go.** The job `test` on Linux x86-64 installs lefthook 2.3.3 with `pipx install lefthook==2.3.3`, as it installs the pre-commit framework 4.7.0, so the test of the real lefthook runs in CI and not only on a computer that has it. The debug build and the tests optimize `tree-sitter`, `tree-sitter-go`, `tree-sitter-language` and the Go reader (`opt-level = 3`), as they already optimize the Rust reader: a parse of a large Go file in a test is then about four times faster, and a slow runner does not pass the time limit of the parse child (D163). The limits of the product do not change. This changes 16b. Proposed by the lead while the owner was away; the owner has not confirmed it. |
| D201 | 2026-12-17 | **The pages of the site name the version in the address of their style and their script:** `/site/site.css?v=<version>` and `/site/site.js?v=<version>` (the part `parts/head.html` has `?v={{VERSION}}`). These two files keep `public, max-age=3600`, so before, a browser could show the new page of a release with the style or the script of the release before it for up to one hour. A new release now has a new address, so the browser fetches them again. The version is the right key: `assets/site/` changes only at a release, for the version that the release publishes (16b, "The version of the site"), and `cargo xtask view --check` refuses a site that is not the one of its sources. The files do not move to `assets/v/<version>/`, because that folder is the view of one version and is kept forever (D84), while the service has only the site of the last release. A name with a hash of the content would need a list of the names in the check of the service and would give an old page a missing style; a query needs no new route, because the service reads only the path. Proposed by the lead while the owner was away; the owner has not confirmed it. |
| D202 | 2026-12-17 | **The site says where ikarita runs in two places: the hero and Install.** Under the main sentence of the home page, a quiet line says `For macOS and Linux. Windows is not supported yet.` At Install, one row with no card shows each platform with an icon, its name and its status as text: `macOS`, `Supported`; `Linux`, `Supported`; `Windows`, `Not yet`, in the quiet colour. The detail of a platform is in a tooltip, on hover and on focus. The page `Start` of the guide shows the same row, smaller, under the sentence about the binary. The README says the same in plain words. The platforms are those of D108. The owner chose this design from a prototype (the branch `prototype/site-platforms`) and confirmed it on 2026-12-17. |
| D203 | 2026-12-17 | **The map shows what runs the app.** Tests, docs, build scripts and one-time helpers are not boxes: one quiet line names them. This is the rule of D35 for each language. Confirmed by the owner on 2026-12-17. |
| D204 | 2026-12-17 | **Each part has one of five roles, the same in each language: App, Inside an app, Data, Outside service, Job.** A library is an App too. A reader gives the role, and the word of its language (D32); the core and the page know only the roles. A new language then needs a new reader, and no change of the core or the page. This changes D31 and D33, and the closed list of kinds of 02a. Confirmed by the owner on 2026-12-17. |
| D205 | 2026-12-17 | **Inside a website, each folder and each code file is a box.** A file is a module, as in the Rust reader. A CSS file is a file of its part, not a box. An HTML page is a page of its part (D33), not a box. Confirmed by the owner on 2026-12-17. |
| D206 | 2026-12-17 | **A Job box is only for a job that the configuration declares,** for example a cron trigger or a queue consumer. A timer in the code has no box: it is on the card of its part. Jobs come in `0.1.0-alpha.7`. Confirmed by the owner on 2026-12-17. |
| D207 | 2026-12-17 | **Each outside service is one box.** There is no box that joins several services. Confirmed by the owner on 2026-12-17. |
| D208 | 2026-12-17 | **tree-sitter is the parser of the new readers, and Rust 1.89 stays the oldest supported version.** The Go reader already uses tree-sitter, and one engine serves each later language. `tree-sitter` stays at 0.26, because 0.27 needs Rust 1.90. `oxc` is not used: its current version needs Rust 1.98. Confirmed by the owner on 2026-12-17. |
| D209 | 2026-12-17 | **A language that ikarita cannot read yet is named, with its number of files, on the card of the first picture and in the guide.** It is not a box. Confirmed by the owner on 2026-12-17. |
| D210 | 2026-12-17 | **The first picture shows closed folders, and the page shows the real path.** At the start, a folder is one closed box with `N inside`. A box with content opens with a click. The boxes of the path are at the top of each picture, and the title is the real path, for example `shop › web › src`. The word "level" is never shown to a person. The map fills almost the whole window. This changes D42 and the words of the page. The form with the folder `crates/` open at the start was refused. Confirmed by the owner on 2026-12-17. |
| D211 | 2026-12-17 | **`N inside ›` has the green of the page in ink, `#22c55e`.** In paper it has the strong accent of that ground, `--accent-strong` (`#1854a8`), with a contrast of 6.5 to 1 on a box; the green has only 2 to 1 there. The owner chose the green on 2026-12-17; the colour of paper is a proposal of the lead, and the owner has not confirmed it. |
| D212 | 2026-12-17 | **The lines are Bezier curves, not lines with right angles, and no line passes behind a box.** This makes D92 and D93 sharper. Confirmed by the owner on 2026-12-17. |
| D213 | 2026-12-17 | **Releases are small.** The owner prefers several small releases to one large release. **The split, proposed by the lead:** (1) `0.1.0-alpha.5`: the five roles inside the tool; the TypeScript and JavaScript reader (packages, folders, files, imports); the line from a Cloudflare Worker to the website that it serves; the path in place of "level"; the green `N inside`; the site text of D202. (2) `0.1.0-alpha.6`: the folder map in the form of D210. (3) `0.1.0-alpha.7`: databases, outside services from known packages, and jobs. (4) `0.1.0-alpha.8`: connections and services found by an address, and the pages and routes of frameworks (Next.js, Express, Astro). The rule and the split are confirmed by the owner on 2026-12-17. |
| D220 | 2026-12-17 | **The parts of TypeScript and JavaScript are the App (`js-app`), its folders (`js-folder`) and its code files (`js-file`).** The stable name is the path, for example `js-app:web` and `js-file:web/src/main.tsx`, not the package name: a folder is unique, a package name is not, and a plain website that gets a `package.json` stays the same part. One reader, `js`, reads both languages (`19a`, `19b`). Proposed by the lead while the owner was away; the owner has not confirmed it. |
| D221 | 2026-12-17 | **An App of JavaScript is a package that runs or is built, a Worker project, or a plain website.** A `package.json` is a package when it shows a sign that it runs (dependencies, an entry, another package that depends on it, a framework file, a script that starts a file, a Worker). With no sign it only holds tools. A package with no code left after D223 is no box either. So a Rust or Go repository with a `package.json` for a linter gets no new box. The reader reads no list of workspaces: each package is found by its file and its name, so npm, pnpm, yarn and bun have one rule (`19a`). Proposed by the lead while the owner was away; the owner has not confirmed it. |
| D222 | 2026-12-17 | **The map keeps the true folders, and an `index.ts` is a box of its own.** The reader does not join a folder that holds only one folder, because one new file next to `src/` would then move each part; the page goes through such a folder with one click. An index file joined with its folder would lose the lines from the start of the program. This sharpens D205 and differs from the proposal in ticket 16 (`19b`). Proposed by the lead while the owner was away; the owner has not confirmed it. |
| D223 | 2026-12-17 | **What is left out of a JavaScript App has fixed names, and a one-time helper is code that only a script reaches.** Tests, stories, types, configuration, scripts, generated, minified, built and third-party files are no boxes. An import of kept code brings back a script, a configuration or a generated file. A file that a script reaches by imports, and that no other kept code reaches, is a helper. A file that nothing imports stays, because a framework can load it by its name. The rule is only for JavaScript in `0.1.0-alpha.5`: the parts of Rust and Go maps stay the same (`19b`, D203). Proposed by the lead while the owner was away; the owner has not confirmed it. |
| D224 | 2026-12-17 | **Each relation from an import is exact, and the reader never guesses.** A module name finds one file by the rules of TypeScript and Node.js (relative paths, `tsconfig.json` paths, package names, `exports`), or the map counts it in what it did not look for. `import type` counts as each other import, because a change of the type can break its user. So no import gives a dashed line (`19c`). Proposed by the lead while the owner was away; the owner has not confirmed it. |
| D225 | 2026-12-17 | **The line from a Worker to its website comes from the Wrangler file and the place of the folder.** `main` gives the App that holds the code. The served folder gives the website with that folder, or the nearest website above it: `web/dist` is the output of `web`. Nothing is built. The line is solid, except in one case: the folder is not in the tree, and the website above it contains another website, whose build could also have written the folder. Then the line is dashed, because the other website can be the right one. A known limit stays: a website next to the target that builds into its folder gives a solid line that is wrong. When no website holds the folder, the map says so and draws no line (`19d`). Proposed by the lead while the owner was away; the owner has not confirmed it. |
| D226 | 2026-12-17 | **A `//` text at the start of a JavaScript file is its description,** when an empty line or an import comes after it. The language has no doc comment for a file, and of 2 663 real files, 1 046 have such a text and only 39 have the `/** */` form. The text of a licence or of a tool does not count (`19b`, D52). Proposed by the lead while the owner was away; the owner has not confirmed it. |
| D227 | 2026-12-17 | **The word, the outputs and the tags of a JavaScript App come only from data:** `package.json`, the Wrangler file and the names of files. A configuration file that is JavaScript counts by its name and is never run. A new output, `website`, joins the list of D36 (`19a`). Proposed by the lead while the owner was away; the owner has not confirmed it. |
| D228 | 2026-12-17 | **A `package.json` or `tsconfig.json` that cannot be read does not stop the tool.** The folder gives the part, not the content, and a Rust or Go repository with a template file must not lose its map after an update. The map names the file. A broken Wrangler file still stops the tool (D134). Each file, list and chain has a limit, and the parse is in the parse child (D163) (`19a`). Proposed by the lead while the owner was away; the owner has not confirmed it. |
| D229 | 2026-12-17 | **The grammars are `tree-sitter-typescript` 0.23.2 and `tree-sitter-javascript` 0.25.0, and a file with an error still gives its imports at the top.** Both are MIT and build with Rust 1.89. The binary grows by about 3.3 MB, from 10.5 MB. These grammars refuse some valid code (2 of 2 663 real files), so an error of the parser does not prove an error in the file; the map says that it reads the file only in part. The goal of speed is 1 000 files in 1 second (`19a`, D208). Proposed by the lead while the owner was away; the owner has not confirmed it. |

# Notes

- D203 to D213 are the answers of the owner on 2026-12-17 to
  [What role does each part have?](/wayfinder/tickets/16-what-role-does-each-part-have.md),
  after a look at pictures and at a prototype. The languages of D17 were
  Rust and Go; TypeScript and JavaScript now follow in `0.1.0-alpha.5`.
  Only the split of D213 is a proposal of the lead.
- D201 is a proposal of the lead on 2026-12-17, in the release commit of
  0.1.0-alpha.4: the owner asked that a new release never shows an old
  style. The owner has not confirmed it yet.
- D192 to D195 are proposals of the lead on 2026-12-17, for task 2 of
  0.1.0-alpha.4: one click on `Share` in the local page gives a link. A
  spike in Chromium, Firefox and WebKit showed that each step works from a
  `file:` page. The owner has not confirmed them yet.
- D188 to D190 are proposals of the lead on 2026-12-17, for task 3 of
  0.1.0-alpha.4: a person whose git uses `~/.githooks` saw four long
  warnings at each command. The owner has not confirmed them yet.
- D182 and D183 are decisions of the lead on 2026-12-16, for the build of
  the site that the owner accepted as a prototype (D180, D181). The numbers
  D172 to D179 are left free for the work on the map of the same day.

- D166 is a decision of the lead on 2026-12-16, under the delegation of
  the owner. It records three choices that the worker of step 20 made
  and the lead accepted: the root certificates from the system (a
  licence outside 16d in the other crate), the `ring` provider with its
  one allowed warning (`aws-lc-rs` needs a large C build), and the
  shape `{ id }` of `commit`, which D162 gave the snapshot; the row of
  `open` in 10d still had `{ id, date }` and is fixed at step 21.

- D164 is a decision of the lead on 2026-12-15, under the delegation of
  the owner, at step 19. The worker of the step found the conflict before
  it wrote the service: the `worker` crate that D86 and 14b name, and the
  rule of 16d that fails each crate with an advisory. The lead chose
  option A of three (a scoped ignore; a Worker without the `worker` crate,
  with `wasm-bindgen` and its own JS entry; a Worker in JS, against D86)
  and made it strict with the ban. The worker proved the ban: a scratch
  dependency on chrono from `ikarita-model` makes `cargo deny --workspace
  check` fail with `bans FAILED` (the probe was not committed).
- D165 is a decision of the lead on 2026-12-16, under the delegation of
  the owner, to settle issues 03 and 04 before step 21 (the release).
  For issue 03 the lead chose option 1 (accept) from three options
  (accept; let the count of the guard go back at more places, with a
  proof for each form; wait for the child process and relax the guard).
  For issue 04 the lead chose option 2 (fix) from two options (accept;
  fix). The worker chose the design within it: one call of `git
  ls-files` with the pathspec `:(top,literal,icase)docs`, the identity
  of the entries on the disk, and, when the folder of the submodule is
  not on the disk, a probe of the disk (`.GIT` and `.git` of the root).
- D163 is a decision of the lead on 2026-12-15, under the delegation of
  the owner, to settle issues 01 and 02 before step 19. The lead chose
  option 3 of issue 02 (a budget and the child process) from three
  options (a budget only; the child process only, where one hostile file
  stops the whole map; both). The worker of step 22 chose the design
  within it: the budget is 10 000 code facts for each file
  ([The Rust reader: relations](/spec/04c-rust-relations.md)), and the
  parse child is in [the command runner](/spec/03e-command-runner.md).
- D162 is a decision of the owner on 2026-12-15, after slice 17c of step
  17: with the full page, the style and the script were 118 KB and the
  page of `example-fleet` 407602 bytes, over the limit of 400 KB of 12g.
  The owner chose to remove from the snapshot each field that the page
  never reads (26205 bytes in that page) and to set the two limits again,
  and to keep the comments of the code.
- D161 is a decision of the lead on 2026-12-15, under the delegation of
  the owner for this finding, after the audit of M2 (finding 6: a build
  from source wrote a version that crates.io does not have into the CI
  job file). The lead chose option A of three (the mark `Cargo.toml.orig`
  of a package; a `+dev` version on `development`; a variable of the
  release workflow alone), and added the adoption by the first release
  build, because the owner uses a build from source in other
  repositories.
- D160 is a decision of the owner on 2026-12-15, after the audit of M2
  (finding 8). The owner chose option B of the audit, the lead's
  recommendation, from three options (the identity of the hook with the
  time of the replacement; the committer of the replaced commit; the
  identity of the hook with the date of the replaced commit).
- D158 and D159 are decisions of the owner on 2026-12-14, after the
  review of the first publish. D158 replaces the secret
  `CARGO_REGISTRY_TOKEN` of `16b`; the release workflow is built in M5.
  D159 comes from the renderer of crates.io (`crates_io_markdown`),
  which sets no `front_matter_delimiter`. The owner added `crates-io.md`
  to the exceptions of the OKF rule.
- D157 is a decision of the owner, taken when the first publish on
  crates.io was prepared. The first publish is `0.1.0-alpha.1`, so the
  tool must read and order a version with a pre-release part. Before
  D157, a version had numbers only.
- D156 is a decision of the owner on 2026-12-14, after the second
  verification of the audit of M1. The readers free their memory, but
  the allocator of macOS keeps freed blocks: eight hostile files of
  2.7 MB each still make the tool use about 4.5 GB there, and a normal
  crate of 300 files needs 16 MB. The owner chose the lead's
  recommendation from four options (a child process, a restart with
  the cache of the allocator off, another allocator, accept). The child
  process needs a change of `03e` and is not specified yet.
- D123–D155 are the rules that the lead proposed while the spec was
  drafted, during the night of 2026-12-13, each marked "proposed" in the
  drafts. The owner confirmed all of them on the same day ("yes to all").
  D123 gives the number that D114 left to the spec. D133 completes D116.
  D135 keeps D38 exact when the compared point changes. D154 adds the version of the tool to the
  committed map, as the one value besides the code (D69).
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
