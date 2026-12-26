---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## What the map did not look for

- Rust code inside macro calls
- Rust relations through a re-export, a glob import or a method call
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- calls through a trait
- entry points of frameworks with no pattern
- folders that a Worker serves and no website of the map holds
  - [`lost/wrangler.jsonc:3`](../../lost/wrangler.jsonc#L3)
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- static folders of Rust code in a library other than tower-http, Actix, Rocket, Warp, rust-embed and include_dir
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux
- which Rust code a cfg condition or a feature turns off
- worker::Router routes that are not in one chain from Router::new

## Descriptions

25 of 31 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Vite website `bundle`](js-app/bundle.md) · [`bundle/package.json`](../../bundle/package.json)
- [Vite website `mono/apps/web`](js-app/mono-apps-web.md) · [`mono/apps/web/package.json`](../../mono/apps/web/package.json)
- [Worker `mono/apps/worker`](js-app/mono-apps-worker.md) · [`mono/apps/worker/package.json`](../../mono/apps/worker/package.json)
- [website `nomain`](js-app/nomain.md) · [`nomain/wrangler.jsonc`](../../nomain/wrangler.jsonc)
- [Vite website `one`](js-app/one.md) · [`one/package.json`](../../one/package.json)
- [Worker `own`](js-app/own.md) · [`own/package.json`](../../own/package.json)
- [Vite website `two`](js-app/two.md) · [`two/package.json`](../../two/package.json)
- [Vite website `two/admin`](js-app/two-admin.md) · [`two/admin/package.json`](../../two/admin/package.json)
- [website `web`](js-app/web.md) · [`web/index.html`](../../web/index.html)
- [TypeScript file `bundle/src/main.ts`](js-app/bundle/src/main~2ets.md) · [`bundle/src/main.ts`](../../bundle/src/main.ts)
- [TypeScript file `mono/apps/web/src/main.ts`](js-app/mono-apps-web/src/main~2ets.md) · [`mono/apps/web/src/main.ts`](../../mono/apps/web/src/main.ts)
- [TypeScript file `mono/apps/worker/src/index.ts`](js-app/mono-apps-worker/src/index~2ets.md) · [`mono/apps/worker/src/index.ts`](../../mono/apps/worker/src/index.ts)
- [TypeScript file `one/src/main.ts`](js-app/one/src/main~2ets.md) · [`one/src/main.ts`](../../one/src/main.ts)
- [JavaScript file `own/public/app.js`](js-app/own/public/app~2ejs.md) · [`own/public/app.js`](../../own/public/app.js)
- [TypeScript file `own/src/index.ts`](js-app/own/src/index~2ets.md) · [`own/src/index.ts`](../../own/src/index.ts)
- [TypeScript file `two/admin/src/main.ts`](js-app/two-admin/src/main~2ets.md) · [`two/admin/src/main.ts`](../../two/admin/src/main.ts)
- [TypeScript file `two/src/main.ts`](js-app/two/src/main~2ets.md) · [`two/src/main.ts`](../../two/src/main.ts)
- [JavaScript file `web/app.js`](js-app/web/app~2ejs.md) · [`web/app.js`](../../web/app.js)
- [folder `bundle/src`](js-app/bundle/src.md) · [`bundle/src/main.ts`](../../bundle/src/main.ts)
- [folder `mono/apps/web/src`](js-app/mono-apps-web/src.md) · [`mono/apps/web/src/main.ts`](../../mono/apps/web/src/main.ts)
- [folder `mono/apps/worker/src`](js-app/mono-apps-worker/src.md) · [`mono/apps/worker/src/index.ts`](../../mono/apps/worker/src/index.ts)
- [folder `one/src`](js-app/one/src.md) · [`one/src/main.ts`](../../one/src/main.ts)
- [folder `own/src`](js-app/own/src.md) · [`own/src/index.ts`](../../own/src/index.ts)
- [folder `two/admin/src`](js-app/two-admin/src.md) · [`two/admin/src/main.ts`](../../two/admin/src/main.ts)
- [folder `two/src`](js-app/two/src.md) · [`two/src/main.ts`](../../two/src/main.ts)

## The top of the repository

The top of the repository has 15 parts and 5 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [crate `api-one`](crate/api-one.md) · Worker · The API. · uses 1, used by 0
- [crate `api-two`](crate/api-two.md) · Worker · The API. · uses 1, used by 0
- [crate `bundle-worker`](crate/bundle-worker.md) · Worker · The Worker of pages that the server renders. · uses 1, used by 0
- [crate `css-worker`](crate/css-worker.md) · Worker · The Worker with a style. · uses 0, used by 0
- [crate `lost-worker`](crate/lost-worker.md) · Worker · A Worker. · uses 0, used by 0
- [crate `plain-worker`](crate/plain-worker.md) · Worker · The Worker of a plain website. · uses 1, used by 0

### Row 2

- [Worker `mono/apps/worker`](js-app/mono-apps-worker.md) · No description yet. · uses 1, used by 0
- [website `nomain`](js-app/nomain.md) · No description yet. · uses 0, used by 0
- [Worker `own`](js-app/own.md) · No description yet. · uses 0, used by 0
- [Vite website `two/admin`](js-app/two-admin.md) · No description yet. · uses 0, used by 0

### Row 3

- [Vite website `bundle`](js-app/bundle.md) · No description yet. · uses 0, used by 1
- [Vite website `mono/apps/web`](js-app/mono-apps-web.md) · No description yet. · uses 0, used by 1
- [Vite website `one`](js-app/one.md) · No description yet. · uses 0, used by 1
- [Vite website `two`](js-app/two.md) · No description yet. · uses 0, used by 1
- [website `web`](js-app/web.md) · No description yet. · uses 0, used by 1
