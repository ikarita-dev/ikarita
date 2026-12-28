---
type: Part
title: "module ikarita::description_file::renew"
description: "Keeps a description current when only the version of ikarita changed."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::description_file`](../description_file.md) › module `ikarita::description_file::renew`

# module `ikarita::description_file::renew`

- Kind: module
- Code: [`src/description_file/renew.rs`](../../../../../src/description_file/renew.rs)

## What it does

> Keeps a description current when only the version of ikarita changed. A newer version can find more in a part, so the part gets another hash with no change of its code. This module gives such an entry its new hash, with the page and the code of HEAD as the proof (29a, D760).

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit aa2b1c7. The code changed after this text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../../ikarita-core.md) · approximate · `use` line · [`src/description_file/renew.rs:3`](../../../../../src/description_file/renew.rs#L3)
- [crate `ikarita-git`](../../ikarita-git.md) · approximate · `use` line, path in the code · [`src/description_file/renew.rs:4`](../../../../../src/description_file/renew.rs#L4)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/description_file/renew.rs:5`](../../../../../src/description_file/renew.rs#L5)
- [module `ikarita::code_tree`](../code_tree.md) · approximate · `use` line, path in the code · [`src/description_file/renew.rs:8`](../../../../../src/description_file/renew.rs#L8)
- [module `ikarita::commands`](../commands.md) · approximate · `use` line · [`src/description_file/renew.rs:9`](../../../../../src/description_file/renew.rs#L9)
- [module `ikarita::comment_reader`](../comment_reader.md) · approximate · `use` line, path in the code · [`src/description_file/renew.rs:10`](../../../../../src/description_file/renew.rs#L10)
- [module `ikarita::folder`](../folder.md) · approximate · `use` line · [`src/description_file/renew.rs:11`](../../../../../src/description_file/renew.rs#L11)
- [module `ikarita::guarded`](../guarded.md) · approximate · `use` line · [`src/description_file/renew.rs:12`](../../../../../src/description_file/renew.rs#L12)
- [module `ikarita::repository`](../repository.md) · approximate · `use` line · [`src/description_file/renew.rs:13`](../../../../../src/description_file/renew.rs#L13)
- [module `ikarita::version`](../version.md) · approximate · `use` line · [`src/description_file/renew.rs:14`](../../../../../src/description_file/renew.rs#L14)

Indirect: 7 more parts, through the parts above.

## Used by

- [module `ikarita::description_file::keep`](keep.md) · approximate · `use` line, path in the code · [`src/description_file/keep.rs:11`](../../../../../src/description_file/keep.rs#L11)

Indirect: 3 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
