---
type: Part
title: "module ikarita-share-service::site"
description: "The pages and the files of the site (D180, 14e \"The pages of the service\"): `/`, `/privacy`, the guide at `/guide/` and `/guide/<page>`, the Docs at `/docs/` and `/docs/<page>`, the live maps at `/example` and `/example/rails`, the page Examples at `/examples` with its maps at `/examples/<name>`, `/robots.txt`, `/sitemap.xml`, the install script at `/install.sh`, the pages for agents at `/llms.txt` and `/setup.md`, and the files at `/site/<path>`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-share-service`](../ikarita-share-service.md) › module `ikarita-share-service::site`

# module `ikarita-share-service::site`

- Kind: module
- Code: [`share-service/src/site.rs`](../../../../share-service/src/site.rs)

## What it does

> The pages and the files of the site (D180, 14e "The pages of the
> service"): `/`, `/privacy`, the guide at `/guide/` and
> `/guide/<page>`, the Docs at `/docs/` and `/docs/<page>`, the live maps at `/example` and
> `/example/rails`, the page Examples at `/examples` with its maps at
> `/examples/<name>`, `/robots.txt`,
> `/sitemap.xml`, the install script at `/install.sh`, the pages for
> agents at `/llms.txt` and `/setup.md`, and the files at `/site/<path>`. A page of the site is a file of
> `assets/site/`; its route is its only address.

## Entry points and pages

None.

## Uses

- [module `ikarita-share-service::answer`](answer.md) · approximate · `use` line, path in the code · [`share-service/src/site.rs:10`](../../../../share-service/src/site.rs#L10)
- [module `ikarita-share-service::pages`](pages.md) · approximate · `use` line · [`share-service/src/site.rs:11`](../../../../share-service/src/site.rs#L11)
- [module `ikarita-share-service::platform`](platform.md) · approximate · `use` line · [`share-service/src/site.rs:12`](../../../../share-service/src/site.rs#L12)

Indirect: 4 more parts, through the parts above.

## Used by

- [module `ikarita-share-service::route`](route.md) · approximate · `use` line, path in the code · [`share-service/src/route.rs:9`](../../../../share-service/src/route.rs#L9)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_share_service__answer["module answer"]
  crate__ikarita_share_service__pages["module pages"]
  crate__ikarita_share_service__platform["module platform"]
  crate__ikarita_share_service__route["module route"]
  crate__ikarita_share_service__site["module site"]:::this
  crate__ikarita_share_service__route -.-> crate__ikarita_share_service__site
  crate__ikarita_share_service__site -.-> crate__ikarita_share_service__answer
  crate__ikarita_share_service__site -.-> crate__ikarita_share_service__pages
  crate__ikarita_share_service__site -.-> crate__ikarita_share_service__platform
  classDef this stroke-width:3px
```
