---
type: Part
title: "module ikarita-reader-go::folders"
description: "The folders that one Go file reads or serves (28a, \"The second release\"): the calls of `os`, `io/ioutil` and `path/filepath`, `//go:embed`, and the static folders of `net/http`, Gin, Echo and Fiber, with the path where the code serves each one."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-go`](../ikarita-reader-go.md) › module `ikarita-reader-go::folders`

# module `ikarita-reader-go::folders`

- Kind: module
- Code: [`crates/reader-go/src/folders.rs`](../../../../crates/reader-go/src/folders.rs)

## What it does

> The folders that one Go file reads or serves (28a, "The second release"): the calls of `os`, `io/ioutil` and `path/filepath`, `//go:embed`, and the static folders of `net/http`, Gin, Echo and Fiber, with the path where the code serves each one.
>
> What a variable of `//go:embed` is for can be in another file or package:
> the reader resolves it when all the files are read (`uses`).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 5 relations of parts inside · [`crates/reader-go/src/folders.rs:8`](../../../../crates/reader-go/src/folders.rs#L8)
- [module `ikarita-reader-go::address`](address.md) · approximate · 1 relation of a part inside · [`crates/reader-go/src/folders/path.rs:9`](../../../../crates/reader-go/src/folders/path.rs#L9)
- [module `ikarita-reader-go::modules`](modules.md) · approximate · 1 relation of a part inside · [`crates/reader-go/src/folders/resolve.rs:11`](../../../../crates/reader-go/src/folders/resolve.rs#L11)
- [module `ikarita-reader-go::package`](package.md) · approximate · 1 relation of a part inside · [`crates/reader-go/src/folders/resolve.rs:12`](../../../../crates/reader-go/src/folders/resolve.rs#L12)
- [module `ikarita-reader-go::parse`](parse.md) · approximate · `use` line · [`crates/reader-go/src/folders.rs:11`](../../../../crates/reader-go/src/folders.rs#L11)
- [module `ikarita-reader-go::paths`](paths.md) · approximate · 1 relation of a part inside · [`crates/reader-go/src/folders/resolve.rs:13`](../../../../crates/reader-go/src/folders/resolve.rs#L13)
- [module `ikarita-reader-go::patterns`](patterns.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`crates/reader-go/src/folders.rs:13`](../../../../crates/reader-go/src/folders.rs#L13)
- [module `ikarita-reader-go::request`](request.md) · approximate · 1 relation of a part inside · [`crates/reader-go/src/folders/resolve.rs:14`](../../../../crates/reader-go/src/folders/resolve.rs#L14)

Indirect: 12 more parts, through the parts above.

## Used by

- [module `ikarita-reader-go::parse`](parse.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/parse.rs:10`](../../../../crates/reader-go/src/parse.rs#L10)

Indirect: 9 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 5 parts inside, 7 related parts outside and 15 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-go::folders::found`](folders/found.md) · What one Go file says of its folders: the JSON of the parse child. · uses 1, used by 0
- [module `ikarita-reader-go::folders::resolve`](folders/resolve.md) · The folders of all the Go packages (28a, D713, D715): where each path starts, and what each folder of `//go:embed` is for, through the names of the packages. · uses 6, used by 0

### Row 2

- [module `ikarita-reader-go::folders::embed`](folders/embed.md) · The folders of `//go:embed` in one file (28a, D715): each variable with its patterns, and where its value goes: to a file server, to a template engine, or to another name of the package. · uses 4, used by 1
- [module `ikarita-reader-go::folders::mount`](folders/mount.md) · The path where a Go program serves a folder (28a, D718): from the call around the file server, through `http.StripPrefix`, the call of the router and one name. · uses 1, used by 1
- [module `ikarita-reader-go::folders::path`](folders/path.md) · The path of a Go expression (28a, D713): its fixed text or its fixed start, through `+`, `filepath.Join`, `fmt.Sprintf` and the names of the function and of the file, at most 4. · uses 3, used by 1
