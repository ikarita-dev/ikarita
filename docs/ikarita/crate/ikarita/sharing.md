---
type: Part
title: "module ikarita::sharing"
description: "What `share` and `unshare` need besides the snapshot and the lock (14a, 14c): the address of the service and the argument of `unshare`, the requests to the service, the local record of the shares, and the delete token."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::sharing`

# module `ikarita::sharing`

- Kind: module
- Code: [`src/sharing.rs`](../../../../src/sharing.rs)

## What it does

> What `share` and `unshare` need besides the snapshot and the lock
> (14a, 14c): the address of the service and the argument of `unshare`,
> the requests to the service, the local record of the shares, and the
> delete token.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · 3 relations of parts inside · [`src/sharing/address.rs:9`](../../../../src/sharing/address.rs#L9)
- [crate `ikarita-share`](../ikarita-share.md) · approximate · 5 relations of parts inside · [`src/sharing.rs:11`](../../../../src/sharing.rs#L11)
- [module `ikarita::errors`](errors.md) · approximate · 1 relation of a part inside · [`src/sharing/answer.rs:8`](../../../../src/sharing/answer.rs#L8)
- [module `ikarita::history`](history.md) · approximate · 2 relations of parts inside · [`src/sharing/answer.rs:9`](../../../../src/sharing/answer.rs#L9)
- [module `ikarita::messages`](messages.md) · approximate · 3 relations of parts inside · [`src/sharing/answer.rs:11`](../../../../src/sharing/answer.rs#L11)
- [module `ikarita::skill`](skill.md) · approximate · 1 relation of a part inside · [`src/sharing/record.rs:20`](../../../../src/sharing/record.rs#L20)
- [module `ikarita::write`](write.md) · approximate · 1 relation of a part inside · [`src/sharing/record.rs:21`](../../../../src/sharing/record.rs#L21)

Indirect: 45 more parts, through the parts above.

## Used by

- [module `ikarita::cli`](cli.md) · approximate · 1 relation of a part inside · [`src/cli/help/comment.rs:5`](../../../../src/cli/help/comment.rs#L5)
- [module `ikarita::commands`](commands.md) · approximate · 19 relations of parts inside · [`src/commands/comment/link.rs:18`](../../../../src/commands/comment/link.rs#L18)
- [module `ikarita::serve`](serve.md) · approximate · 1 relation of a part inside · [`src/serve/routes.rs:15`](../../../../src/serve/routes.rs#L15)
- [module `ikarita::setup`](setup.md) · approximate · 1 relation of a part inside · [`src/setup/comment_job.rs:15`](../../../../src/setup/comment_job.rs#L15)

Indirect: 25 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 4 parts inside, 11 related parts outside and 26 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::sharing::answer`](sharing/answer.md) · What an answer of the share service means for `share` and `unshare` (14c, "The errors", step 7 and the table of `unshare`). · uses 6, used by 1
- [module `ikarita::sharing::record`](sharing/record.md) · The local record of the shares that this computer made (14c, "The local record"): `shares.json` in the data folder of the user, with the delete token of each share and never its key. · uses 7, used by 1

### Row 2

- [module `ikarita::sharing::address`](sharing/address.md) · The address of a share service (14a, "The address of the service"): the default, the option and the variable, the check and the normalised form; and the argument of `unshare`: a shared link or an identifier (14c, "unshare"). · uses 2, used by 6
- [module `ikarita::sharing::client`](sharing/client.md) · The requests of `share` and `unshare` to the share service (14c, "The request"): `ureq` with rustls, its `ring` provider and the root certificates of the system (16d). · uses 4, used by 3
