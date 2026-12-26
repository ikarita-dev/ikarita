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

- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- addresses whose host is not a fixed text
  - [`app/src/dyn.ts:2`](../../app/src/dyn.ts#L2)
- calls over the network with no fixed address or path in the code
- entry points of frameworks with no pattern
- imports of a name that no package.json declares
  - [`app/src/Footer.tsx:1`](../../app/src/Footer.tsx#L1)
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

13 of 14 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [TypeScript file `app/src/Footer.tsx`](js-app/app/src/+f+ooter~2etsx.md) · [`app/src/Footer.tsx`](../../app/src/Footer.tsx)
- [TypeScript file `app/src/client.ts`](js-app/app/src/client~2ets.md) · [`app/src/client.ts`](../../app/src/client.ts)
- [TypeScript file `app/src/dyn.ts`](js-app/app/src/dyn~2ets.md) · [`app/src/dyn.ts`](../../app/src/dyn.ts)
- [TypeScript file `app/src/forecast.ts`](js-app/app/src/forecast~2ets.md) · [`app/src/forecast.ts`](../../app/src/forecast.ts)
- [TypeScript file `app/src/images.ts`](js-app/app/src/images~2ets.md) · [`app/src/images.ts`](../../app/src/images.ts)
- [TypeScript file `app/src/links.ts`](js-app/app/src/links~2ets.md) · [`app/src/links.ts`](../../app/src/links.ts)
- [TypeScript file `app/src/local.ts`](js-app/app/src/local~2ets.md) · [`app/src/local.ts`](../../app/src/local.ts)
- [TypeScript file `app/src/mail.ts`](js-app/app/src/mail~2ets.md) · [`app/src/mail.ts`](../../app/src/mail.ts)
- [TypeScript file `app/src/main.ts`](js-app/app/src/main~2ets.md) · [`app/src/main.ts`](../../app/src/main.ts)
- [TypeScript file `app/src/notes.ts`](js-app/app/src/notes~2ets.md) · [`app/src/notes.ts`](../../app/src/notes.ts)
- [TypeScript file `app/src/repo.ts`](js-app/app/src/repo~2ets.md) · [`app/src/repo.ts`](../../app/src/repo.ts)
- [TypeScript file `app/src/svg.ts`](js-app/app/src/svg~2ets.md) · [`app/src/svg.ts`](../../app/src/svg.ts)
- [folder `app/src`](js-app/app/src.md) · [`app/src/Footer.tsx`](../../app/src/Footer.tsx)

## The top of the repository

The top of the repository has 5 parts and 4 relations.

```mermaid
flowchart TB
  js_app__app("command-line program app")
  outside_service__service_github[/"code hosting service GitHub"/]
  outside_service__service_resend[/"email service Resend"/]
  outside_service__web_address_nasa_Dgov[/"web address nasa.gov"/]
  outside_service__web_address_typeform_Dcom[/"web address api.typeform.com"/]
  js_app__app -.-> outside_service__service_github
  js_app__app --> outside_service__service_resend
  js_app__app -.-> outside_service__web_address_nasa_Dgov
  js_app__app -.-> outside_service__web_address_typeform_Dcom
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores and the outside services are in the last rows.

### Row 1

- [command-line program `app`](js-app/app.md) · A program that sends mail and reads the pictures of the day. · uses 4, used by 0

### Row 2

- [code hosting service `GitHub`](outside-service/service-github.md) · Code hosting service. · uses 0, used by 1
- [email service `Resend`](outside-service/service-resend.md) · Email service. · uses 0, used by 1
- [web address `nasa.gov`](outside-service/web-address-nasa.gov.md) · Web address. · uses 0, used by 1
- [web address `api.typeform.com`](outside-service/web-address-typeform.com.md) · Web address. · uses 0, used by 1
