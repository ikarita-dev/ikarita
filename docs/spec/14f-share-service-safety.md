---
type: Spec
title: "ikarita v0 spec — the share service: safety and own hosting"
description: "Specifies the log of the share service, what an operator can and cannot see, the tools against abuse, how a company hosts its own share service, what stays stable for each service, and the door for the private link."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-16T17:55:38+09:00" }
---

This file is the sixth of six files on sharing. It specifies the safety
of the share service as an operator runs it: the log, what an operator
can and cannot see, and the tools against abuse. It also specifies how a
company hosts its own share service.

The routes, the stored object, the limits and the views are in
[The share service](/spec/14b-share-service.md). The safety of the pages
and their headers are in
[Sharing: the shared page](/spec/14e-shared-page.md).

# Safety

## The log

The Worker writes no log line with the address of a sender, a header, an
identifier or the size of a share. It writes one line only for a failure
of its own (a failure of the bucket), with the route and the error:
`<route>: <error>`, where the route is the pattern (`GET
/api/v1/shares/<id>`), never the path, and each copy of the identifier in
the text of the error is written `<id>`. The
Workers logs of Cloudflare (`observability`) are off in the configuration
of the service. What Cloudflare itself records about a request is outside
the tool, and the privacy page says so.

## What an operator can and cannot see

| An operator can see | An operator can never see |
| --- | --- |
| the identifier, the size, the time of creation and of expiry, the version of the tool, the hash of the delete token | the map, the name of the repository, the key, the position |
| at request time: the address of the sender and the headers of the request | the delete token after the request |

A person who opens a link trusts the service that gives the view: a
changed view could read the key. This cost is accepted; own hosting is the
answer for a company that does not accept it (D87, D90).

## Abuse

A locked item is opaque bytes. The tools against abuse are the size limit,
the limits of requests, the expiry and `unshare`. The privacy page gives the
address of `REPORT_ADDRESS` (for `ikarita.dev`: `report@ikarita.dev`) and
asks for the complete link. The operator deletes a share with
`wrangler r2 object delete <bucket>/shares/<id> --remote`. With an empty
`REPORT_ADDRESS`, the privacy page shows no report line, and says
`The operator of this share service gave no address to report a shared map.`
The report line is
`To report a shared map, write to <a href="mailto:<address>"><address></a> with its complete link.`,
with the address escaped as text.

`share-service/wrangler.toml` holds no account, no route, no domain and
no report address: its `REPORT_ADDRESS` is empty, and the operator of a
service sets its own address with its own domain for its own deploy (for
`ikarita.dev`: `report@ikarita.dev`, set at the deploy of step 21). Its
`[env.test]` has `report@share.example` (a reserved domain), for the
tests.

# Hosting your own service

A company can host its own share service (D87, D90):

1. Deploy the Worker of the repository with its own bucket, its own
   domain and its own `REPORT_ADDRESS`; add the lifecycle rule
   (`wrangler r2 bucket lifecycle add <bucket> expire-shares shares/ --expire-days 91`).
2. Put it behind its own sign-in, for the routes `/s/*` and
   `GET /api/v1/shares/*`. The routes `POST /api/v1/shares` and
   `DELETE /api/v1/shares/*` stay open to the network of the company,
   because the tool sends no sign-in header; they carry only locked bytes (D143).
3. Set `IKARITA_SHARE_SERVICE=https://<its domain>` on the computers of
   the developers.

The spec keeps these stable for each service: the API version 1, the
layout `IKS1` of the locked bytes, and the form of the link
`<service>/s/<id>#k=<key>&<position>`. A change to one of them is a new
version (`/api/v2/`, `IKS2`), and the old one keeps working.

**The door for the private link (D90).** Each share is one item with its
own identifier, and the form of the link does not change. A private link
can later add a check of the reader at `GET /s/<id>` and
`GET /api/v1/shares/<id>`, with no change of the link, the lock or the
tool. v0 designs nothing more ([After v0](/spec/17-after-v0.md)).

# Tests

1. The Worker writes no log line for a request that succeeds; for a
   failure of the bucket it writes one line with the route and the error,
   and no identifier, no address and no header. A unit test with the
   stand-in of the bucket: the local runtime cannot make the bucket fail.
2. With an empty `REPORT_ADDRESS`, the privacy page has no report line: a
   unit test, and `tests/share.rs` with `wrangler dev --var
   REPORT_ADDRESS:` (empty).

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D83 | What an operator can and cannot see |
| D86 | Abuse |
| D87 | What an operator can and cannot see; Hosting your own service |
| D90 | Hosting your own service (the door for the private link) |
| D143 | Hosting your own service |

# Related

- [The share service](/spec/14b-share-service.md)
- [Sharing: the snapshot and the link](/spec/14a-sharing.md)
- [Sharing: the shared page](/spec/14e-shared-page.md)
- [Sharing: the lock](/spec/14d-share-lock.md)
- [After v0](/spec/17-after-v0.md)
