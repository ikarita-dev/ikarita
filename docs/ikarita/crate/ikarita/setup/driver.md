---
type: Part
title: "module ikarita::setup::driver"
description: "The merge setting of the clone (11b, \"Installing the hooks\", step 4; 11d): the two local keys `merge.<name>.name` and `merge.<name>.driver`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::setup`](../setup.md) › module `ikarita::setup::driver`

# module `ikarita::setup::driver`

- Kind: module
- Code: [`src/setup/driver.rs`](../../../../../src/setup/driver.rs)

## What it does

> The merge setting of the clone (11b, "Installing the hooks", step 4;
> 11d): the two local keys `merge.<name>.name` and
> `merge.<name>.driver`. They are set when the four hooks call the tool,
> and the keys with a value of the tool are removed when they do not
> (audit of M2, findings 4 and 20). The driver is a command for `sh`:
> `<name> merge-driver` from the folders of the `PATH` outside of the
> repository, else from the path of the binary that set it, else the normal text merge of
> git (`git merge-file`), so a merge with no tool never loses a change
> (finding 5). `merge-driver`
> exits 0 (merged) or 1 (a conflict); each other exit (an older tool
> with no `merge-driver`: a usage error, exit 2) goes to the next one,
> so the result of a working driver is never merged again (audit of M3).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/setup/driver.rs:18`](../../../../../src/setup/driver.rs#L18)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line · [`src/setup/driver.rs:22`](../../../../../src/setup/driver.rs#L22)
- [module `ikarita::output`](../output.md) · approximate · `use` line · [`src/setup/driver.rs:23`](../../../../../src/setup/driver.rs#L23)
- [module `ikarita::repository`](../repository.md) · approximate · `use` line · [`src/setup/driver.rs:24`](../../../../../src/setup/driver.rs#L24)
- [module `ikarita::setup::script`](script.md) · approximate · `use` line · [`src/setup/driver.rs:20`](../../../../../src/setup/driver.rs#L20)
- [module `ikarita::setup::search_path`](search_path.md) · approximate · `use` line · [`src/setup/driver.rs:21`](../../../../../src/setup/driver.rs#L21)

Indirect: 16 more parts, through the parts above.

## Used by

- [module `ikarita::setup::install`](install.md) · approximate · `use` line · [`src/setup/install.rs:14`](../../../../../src/setup/install.rs#L14)

Indirect: 7 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
