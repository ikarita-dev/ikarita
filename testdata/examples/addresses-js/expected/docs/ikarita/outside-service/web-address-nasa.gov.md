---
type: Part
title: "web address nasa.gov"
description: "Web address."
x-ikarita-format: "1"
---

[Map](../README.md) › web address `nasa.gov`

# web address `nasa.gov`

- Kind: web address
- Role: outside service
- Code: [`app/src/forecast.ts:2`](../../../app/src/forecast.ts#L2)

## Used for

`app › src ›`

- [TypeScript file `app/src/forecast.ts`](../js-app/app/src/forecast~2ets.md): No description in the code. Address `api.nasa.gov`.
- [TypeScript file `app/src/images.ts`](../js-app/app/src/images~2ets.md): No description in the code. Address `images-api.nasa.gov`.

## What it does

- Host: `api.nasa.gov`
- Host: `images-api.nasa.gov`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.
- Whether the code calls this address in production. The map found the address as a text in the code.

## Uses

None.

## Used by

- [command-line program `app`](../js-app/app.md) · approximate · 2 relations of parts inside · [`app/src/forecast.ts:2`](../../../app/src/forecast.ts#L2)

## Neighbours

```mermaid
flowchart TB
  js_app__app("command-line program app")
  outside_service__web_address_nasa_Dgov[/"web address nasa.gov"/]:::this
  js_app__app -.-> outside_service__web_address_nasa_Dgov
  classDef this stroke-width:3px
```
