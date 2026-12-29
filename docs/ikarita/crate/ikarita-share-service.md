---
type: Part
title: "crate ikarita-share-service"
description: "The share service: one Cloudflare Worker that stores and serves locked snapshots."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `ikarita-share-service`

# crate `ikarita-share-service`

- Kind: crate
- Output: Worker
- Code: [`share-service/src/lib.rs`](../../../share-service/src/lib.rs)
- Tags: `worker`

## What it does

The `description` in `Cargo.toml`: The share service: one Cloudflare Worker that stores and serves locked snapshots.

The doc comment:

> The share service: one Cloudflare Worker that stores and serves locked snapshots.
>
> It stores only locked bytes and cannot read them (D83): it has the
> layout of the share crate without its feature `lock`. The rules are
> written against `platform::Platform`, so that the unit tests run them
> natively with a stand-in of the bucket, the rate limits and the assets;
> `cloudflare.rs` binds them to the Workers runtime (14b, 14e, 14f).

## Entry points and pages

- Worker `fetch` · [`share-service/src/lib.rs:30`](../../../share-service/src/lib.rs#L30)
- Worker `scheduled` · [`share-service/src/lib.rs:41`](../../../share-service/src/lib.rs#L41)

## Uses

- [crate `ikarita-share`](ikarita-share.md) · exact · Cargo dependency, and 7 relations of parts inside · [`share-service/Cargo.toml:14`](../../../share-service/Cargo.toml#L14)
- [R2 bucket `ikarita-shares`](../data-store/r2-ikarita-shares.md) · exact · 1 relation of a part inside · [`share-service/src/cloudflare.rs:26`](../../../share-service/src/cloudflare.rs#L26)

Indirect: 2 more parts, through the parts above.

## Used by

- [cron trigger `ikarita-share`](../job/cron-trigger-ikarita-share.md) · exact · runs `scheduled` · [`share-service/wrangler.toml:45`](../../../share-service/wrangler.toml#L45)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_share("crate ikarita-share · library")
  crate__ikarita_share_service("crate ikarita-share-service · Worker"):::this
  job__cron_trigger_ikarita_share>"cron trigger ikarita-share"]
  data_store__r2_ikarita_shares[("R2 bucket ikarita-shares")]
  crate__ikarita_share_service --> crate__ikarita_share
  crate__ikarita_share_service --> data_store__r2_ikarita_shares
  job__cron_trigger_ikarita_share --> crate__ikarita_share_service
  classDef this stroke-width:3px
```

## Inside

This part has 13 parts inside, 2 related parts outside and 33 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-share-service::cloudflare`](ikarita-share-service/cloudflare.md) · The real platform: the bindings of `wrangler.toml` in the Workers runtime (14b, "The parts of the service"), and the request and the answer of the runtime. · uses 3, used by 0
- [module `ikarita-share-service::route`](ikarita-share-service/route.md) · The routes of the service (14b, "The API, version 1"), with no other route: each request goes through `answer`, which gives each header of the answer in one place (14e). · uses 7, used by 0
- [module `ikarita-share-service::sweep`](ikarita-share-service/sweep.md) · The scheduled handler (14b, "Expiry", guard 2): it lists `shares/` page by page and deletes each share whose `expires` is not after the time of the run, with at most 40 calls to the bucket in one run. · uses 2, used by 0
- [static folder `share-service/assets`](ikarita-share-service/static-folder-assets.md) · Static folder: files `118 .js, 113 .html, 62 .css, 47 other`. · uses 0, used by 0

### Row 2

- [module `ikarita-share-service::api`](ikarita-share-service/api.md) · The API version 1 (14b): `POST /api/v1/shares`, and `GET` and `DELETE` of `/api/v1/shares/<id>`. · uses 6, used by 1
- [module `ikarita-share-service::pages`](ikarita-share-service/pages.md) · The pages and the files of the service (14b, 14e): `GET /s/<id>`, the files of a view at `/v/<version>/<file>`, and the pages `not-found`, `no-page`, `stopped` and `service-error`. · uses 5, used by 2
- [module `ikarita-share-service::site`](ikarita-share-service/site.md) · The pages and the files of the site (D180, 14e "The pages of the service"): `/`, `/privacy`, the guide at `/guide/` and `/guide/<page>`, the Docs at `/docs/` and `/docs/<page>`, the live maps at `/example` and `/example/rails`, the page Examples at `/examples` with its maps at `/examples/<name>`, `/robots.txt`, `/sitemap.xml`, the install script at `/install.sh`, the pages for agents at `/llms.txt` and `/setup.md`, and the files at `/site/<path>`. · uses 3, used by 1

### Row 3

- [module `ikarita-share-service::answer`](ikarita-share-service/answer.md) · The answers of the service and their headers (14e, "The headers"): the headers of each answer, the content policy, the `Cache-Control` of each route, and the JSON errors of the API (14b). · uses 1, used by 6
- [module `ikarita-share-service::cors`](ikarita-share-service/cors.md) · The answers to a local page (14b, "A share from a local page"; D193): the page that `open` writes is a file, so its browser sends `Origin: null`. · uses 3, used by 1
- [module `ikarita-share-service::platform`](ikarita-share-service/platform.md) · The seam between the rules of the service and the Workers runtime: the bucket `SHARES`, the three rate limiting bindings, the assets `ASSETS`, the random source and the log. · uses 0, used by 8
- [module `ikarita-share-service::sender`](ikarita-share-service/sender.md) · The sender of a request, as the key of a rate limit (14b, "The limit of requests"), and the check of a delete token. · uses 0, used by 2
- [module `ikarita-share-service::share`](ikarita-share-service/share.md) · A stored share: its key in the bucket and its metadata (14b, "The stored object"). · uses 3, used by 3
- [module `ikarita-share-service::time`](ikarita-share-service/time.md) · The dates of the service: RFC 3339 in UTC to the second (`2026-12-13T08:15:42Z`), with its own code (16d: the tool formats a date with its own code, and the service does the same). · uses 0, used by 2
