---
type: Part
title: "crate ikarita-core"
description: "From the facts of the readers to the map data, the levels, the change, the impact, the places and the pages of the committed map."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `ikarita-core`

# crate `ikarita-core`

- Kind: crate
- Output: library
- Code: [`crates/core/src/lib.rs`](../../../crates/core/src/lib.rs)

## What it does

The `description` in `Cargo.toml`: From the facts of the readers to the map data, the levels, the change, the impact, the places and the pages of the committed map.

The doc comment:

> From the facts of the readers to the map data, the levels, the change, the impact, the places and the pages of the committed map.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](ikarita-model.md) · exact · Cargo dependency, `use` line, and 152 relations of parts inside · [`crates/core/Cargo.toml:11`](../../../crates/core/Cargo.toml#L11)

Indirect: 1 more part, through the parts above.

## Used by

- [crate `ikarita`](ikarita.md) · exact · Cargo dependency, and 56 relations of parts inside · [`Cargo.toml:87`](../../../Cargo.toml#L87)
- [crate `xtask`](xtask.md) · exact · Cargo dependency, and 2 relations of parts inside · [`xtask/Cargo.toml:12`](../../../xtask/Cargo.toml#L12)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita("crate ikarita · library, binary")
  crate__ikarita_core("crate ikarita-core · library"):::this
  crate__ikarita_model("crate ikarita-model · library")
  crate__xtask("crate xtask · binary")
  crate__ikarita --> crate__ikarita_core
  crate__ikarita_core --> crate__ikarita_model
  crate__xtask --> crate__ikarita_core
  classDef this stroke-width:3px
```

## Inside

This part has 40 parts inside, 2 related parts outside and 188 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-core::impact`](ikarita-core/impact.md) · The reference walk of the impact view (07d, D47, D49, D140). · uses 5, used by 0
- [module `ikarita-core::touched`](ikarita-core/touched.md) · What a change of files touches, for a person who reads a pull request (37a): the changed parts, the URLs that use each one, and the URLs to check first. · uses 6, used by 1

### Row 2

- [module `ikarita-core::differs`](ikarita-core/differs.md) · What each address does now that it did not do before (36b): the ways of the addresses at two points of the code, and what is different between them. · uses 9, used by 2
- [module `ikarita-core::entries`](ikarita-core/entries.md) · The entries of the description files in the map (29a, D513 to D517): puts the text of each entry before the texts of the code, computes the hash of the code of a part, and names the file of each part. · uses 9, used by 1

### Row 3

- [module `ikarita-core::addresses`](ikarita-core/addresses.md) · The address join (22a, D304 to D308): each `AddressFact` of a reader goes to the Worker of an own host, to a service of the catalog, or to a web address, by the steps of 22a; the core makes the web address parts. · uses 4, used by 7
- [module `ikarita-core::pages`](ikarita-core/pages.md) · The committed map (09a–09e, D71, D101, D110, D113): the bytes of each file of the folder `docs/<name>/`, made in memory from the map data. · uses 9, used by 2

### Row 4

- [module `ikarita-core::levels`](ikarita-core/levels.md) · The levels of the map (07b, D31, D41, D50): the parts of each level, its boxes and lines, the picture that the places need (08a), its counts, and where the page starts. · uses 6, used by 8
- [module `ikarita-core::neighbours`](ikarita-core/neighbours.md) · The neighbours of each part, for the card and the committed map (07b, "The neighbours of a part", D40, D43, D48, D49): the direct parts that it uses and that use it, on the level that it is on, and the number of indirect parts. · uses 2, used by 2
- [module `ikarita-core::run`](ikarita-core/run.md) · The run of the readers (07a, "The run"): which readers recognise the files, their run at the same time, and their errors. · uses 6, used by 18

### Row 5

- [module `ikarita-core::build`](ikarita-core/build.md) · The map data of one tree from the facts of the readers (07a): the check, the join of the hosted Apps (D423), the join (07e), the join of the jobs (21c), the address join (22a), the path join (22c), the catalog join (21a), the folders that the code reads (28a), the merge, the descriptions, the files and their hashes, what the map did not look for, and the final sort. · uses 28, used by 8
- [module `ikarita-core::flow`](ikarita-core/flow.md) · The picture of a request in an App whose folders have no fixed names (33c, 33d): the folders of `src/` by what a request reaches in them, with one shared line for each relation that several of them have. · uses 8, used by 6

### Row 6

- [module `ikarita-core::check`](ikarita-core/check.md) · The check of the facts of each reader (03a, "The core checks the facts"; 07a). · uses 4, used by 1
- [module `ikarita-core::files`](ikarita-core/files.md) · The files of each part (07a, "The files"; 02b, "The files of a part"; D126): the files that are never owned, the own files, the other files by the deepest folder, and the order. · uses 2, used by 1
- [module `ikarita-core::not_looked_for`](ikarita-core/not_looked_for.md) · What the map did not look for (07a; 02b, D46): the general entries, the entries of each reader that ran and the entries of the core. · uses 8, used by 1
- [module `ikarita-core::places`](ikarita-core/places.md) · The places of one level (08a, 08b, D91, D92): the rows of the boxes and the order in each row, the place of each box, the frame of the open part, and the route of each line, with the text form of each number. · uses 5, used by 3
- [module `ikarita-core::request`](ikarita-core/request.md) · The picture of a request (33a, 33b): the stations of an App, the frames and the boxes of its picture, the numbers on its boxes, the words on its lines, and the places of all of them. · uses 12, used by 11

### Row 7

- [module `ikarita-core::change`](ikarita-core/change.md) · The change between the compared map and now (07c, D44, D50, D51, D53, D99): the change of each part, of its entry points and pages, the marks and lines of each level, and the counts. · uses 6, used by 2
- [module `ikarita-core::content`](ikarita-core/content.md) · The content of each part (07a, "The content of a part"): the hash of each of its files and of its span. · uses 4, used by 2
- [module `ikarita-core::folder_parts`](ikarita-core/folder_parts.md) · The content folders and the static folders (28a, 28b): one part for each folder that the code reads, the line of each read, the files and facts of the folder parts, and the folders with nothing in them, which are no part. · uses 5, used by 6
- [module `ikarita-core::join`](ikarita-core/join.md) · The join by a shared name (07e, D78): each binding fact of the code becomes zero, one or more facts with `to`, by the candidates of its name, the top parts that run its code (D136), the Wrangler files whose Worker they are (D361), and else their Wrangler folders. · uses 4, used by 2
- [module `ikarita-core::runs`](ikarita-core/runs.md) · The join of a job (21c, "The relations of a job"; D281): each `RunsFact` names the `main` of a Worker and a handler, and the core finds the part that runs the job, as the join of a served folder finds the Worker (19d). · uses 4, used by 2
- [module `ikarita-core::served`](ikarita-core/served.md) · The join of the website that a Worker serves (19d, "The join"; D225): each fact `served-folder` of a reader has two paths, and the core finds the two parts by their folders. · uses 5, used by 8

### Row 8

- [module `ikarita-core::calls`](ikarita-core/calls.md) · The line from a website to its API (22c, "The line from a website to its API"; D310, D311): each call of a file of a website to a path of its own site goes to the part that serves that path. · uses 4, used by 3
- [module `ikarita-core::describe`](ikarita-core/describe.md) · The descriptions (07a, "The descriptions"; 02b, D52, D117): the uniform text, and the description of a part from its `docComment` and its `manifestDescription`. · uses 2, used by 2
- [module `ikarita-core::error`](ikarita-core/error.md) · The errors that stop the core (03a, 07a). · uses 2, used by 6
- [module `ikarita-core::outside`](ikarita-core/outside.md) · Says which code of the repository is in no part of the map because of its place: a git submodule, and Go and Rust files with no manifest above them. · uses 2, used by 2
- [module `ikarita-core::services`](ikarita-core/services.md) · The catalog join (21a, D278): the services and the databases from the `PackageFact`s of all readers, their relations `package` and their facts. · uses 4, used by 3
- [module `ikarita-core::tree`](ikarita-core/tree.md) · Makes the list "Parts": the folders and files of the repository as GitHub lists them, with the row of each part and the reason of each folder with no part. · uses 5, used by 5

### Row 9

- [module `ikarita-core::code_text`](ikarita-core/code_text.md) · The text of the code of a file for its hash (29a, "The hash of the code"; D595): the text without its comments, without the empty lines and without the spaces at the end of a line. · uses 1, used by 2
- [module `ikarita-core::frameworks`](ikarita-core/frameworks.md) · Has the table of what the map gives for each framework, with the example repositories that prove it. · uses 2, used by 1
- [module `ikarita-core::hash`](ikarita-core/hash.md) · The hashes of the content of a part (07a, D34, D44): the lines of a file, the hash of a file, the oid of a Git LFS pointer and the hash of a span. · uses 0, used by 3
- [module `ikarita-core::hosted`](ikarita-core/hosted.md) · The join of the Apps that only build the code of an App of another reader (27a, "One box for a Rails app"; D423): the JavaScript of a Rails app sits inside the Rails app. · uses 2, used by 2
- [module `ikarita-core::local`](ikarita-core/local.md) · The line from a local address to a program of the repository (27c, "Local addresses", D441): a string `http://127.0.0.1:<port>` or `http://localhost:<port>` of the code reaches the one program whose start script listens on that port. · uses 2, used by 1
- [module `ikarita-core::merge`](ikarita-core/merge.md) · The merge of the relations (07a, "The merge of the relations"; 02b, D48): drop, group, `found`, `exact` and the order. · uses 1, used by 9

### Row 10

- [module `ikarita-core::not_read`](ikarita-core/not_read.md) · The languages that no reader reads (D209, D230): the core counts the files of the tree by their extension, with a fixed table, and leaves out the files in a skipped path (03a). · uses 1, used by 3
- [module `ikarita-core::reach`](ikarita-core/reach.md) · Finds the routes that reach each file of an app, thus the pages that a person must check after a change, and gives the way of each address the files that send it and join it, with what its reader does not follow. · uses 3, used by 5
- [module `ikarita-core::sentence`](ikarita-core/sentence.md) · The first sentence of the text of a doc comment (02b, "The first sentence"). · uses 0, used by 3
- [module `ikarita-core::shown_at`](ikarita-core/shown_at.md) · Where the website shows a content folder (28a, "Where the content is shown"; D508): the pages and the REST routes that the relations of the map reach from the parts that read the folder. · uses 1, used by 1
- [module `ikarita-core::source`](ikarita-core/source.md) · The bytes of the files of a tree. · uses 0, used by 5
- [module `ikarita-core::unread`](ikarita-core/unread.md) · Names the manifests that ikarita cannot read or that are empty, so that no description goes with a part that is only hidden. · uses 2, used by 1
