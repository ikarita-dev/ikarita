---
type: Part
title: "command-line program app"
description: "A program that sends mail and reads the pictures of the day."
x-ikarita-format: "1"
---

[Map](../README.md) › command-line program `app`

# command-line program `app`

- Kind: command-line program
- Code: [`app/package.json`](../../../app/package.json)
- Tags: `vite`

## What it does

The `description` in `package.json`: A program that sends mail and reads the pictures of the day.

Not on the map: 1 test, 1 configuration file.

## Entry points and pages

None.

## Uses

- [code hosting service `GitHub`](../outside-service/service-github.md) · approximate · 1 relation of a part inside · [`app/src/repo.ts:2`](../../../app/src/repo.ts#L2)
- [email service `Resend`](../outside-service/service-resend.md) · exact · package `resend`, and 1 relation of a part inside · [`app/package.json:9`](../../../app/package.json#L9)
- [web address `nasa.gov`](../outside-service/web-address-nasa.gov.md) · approximate · 2 relations of parts inside · [`app/src/forecast.ts:2`](../../../app/src/forecast.ts#L2)
- [web address `api.typeform.com`](../outside-service/web-address-typeform.com.md) · approximate · 1 relation of a part inside · [`app/src/client.ts:3`](../../../app/src/client.ts#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app__app("command-line program app"):::this
  outside_service__service_github[/"code hosting service GitHub"/]
  outside_service__service_resend[/"email service Resend"/]
  outside_service__web_address_nasa_Dgov[/"web address nasa.gov"/]
  outside_service__web_address_typeform_Dcom[/"web address api.typeform.com"/]
  js_app__app -.-> outside_service__service_github
  js_app__app --> outside_service__service_resend
  js_app__app -.-> outside_service__web_address_nasa_Dgov
  js_app__app -.-> outside_service__web_address_typeform_Dcom
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 4 related parts outside and 4 relations.

```mermaid
flowchart TB
  outside_service__service_github[/"code hosting service GitHub"/]:::outside
  outside_service__service_resend[/"email service Resend"/]:::outside
  outside_service__web_address_nasa_Dgov[/"web address nasa.gov"/]:::outside
  outside_service__web_address_typeform_Dcom[/"web address api.typeform.com"/]:::outside
  subgraph js_app__app ["command-line program app"]
    js_app__app__src["folder src"]
  end
  js_app__app__src -.-> outside_service__service_github
  js_app__app__src --> outside_service__service_resend
  js_app__app__src -.-> outside_service__web_address_nasa_Dgov
  js_app__app__src -.-> outside_service__web_address_typeform_Dcom
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `app/src`](app/src.md) · No description in the code. · uses 4, used by 0
