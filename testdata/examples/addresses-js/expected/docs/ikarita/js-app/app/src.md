---
type: Part
title: "folder app/src"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [command-line program `app`](../app.md) › folder `app/src`

# folder `app/src`

- Kind: folder
- Code: [`app/src/Footer.tsx`](../../../../app/src/Footer.tsx)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [code hosting service `GitHub`](../../outside-service/service-github.md) · approximate · 1 relation of a part inside · [`app/src/repo.ts:2`](../../../../app/src/repo.ts#L2)
- [email service `Resend`](../../outside-service/service-resend.md) · exact · 1 relation of a part inside · [`app/src/mail.ts:1`](../../../../app/src/mail.ts#L1)
- [web address `nasa.gov`](../../outside-service/web-address-nasa.gov.md) · approximate · 2 relations of parts inside · [`app/src/forecast.ts:2`](../../../../app/src/forecast.ts#L2)
- [web address `api.typeform.com`](../../outside-service/web-address-typeform.com.md) · approximate · 1 relation of a part inside · [`app/src/client.ts:3`](../../../../app/src/client.ts#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app__app__src["folder src"]:::this
  outside_service__service_github[/"code hosting service GitHub"/]:::outside
  outside_service__service_resend[/"email service Resend"/]:::outside
  outside_service__web_address_nasa_Dgov[/"web address nasa.gov"/]:::outside
  outside_service__web_address_typeform_Dcom[/"web address api.typeform.com"/]:::outside
  js_app__app__src -.-> outside_service__service_github
  js_app__app__src --> outside_service__service_resend
  js_app__app__src -.-> outside_service__web_address_nasa_Dgov
  js_app__app__src -.-> outside_service__web_address_typeform_Dcom
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 12 parts inside, 4 related parts outside and 15 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `app/src/Footer.tsx`](src/+f+ooter~2etsx.md) · No description in the code. · uses 0, used by 0
- [TypeScript file `app/src/main.ts`](src/main~2ets.md) · No description in the code. · uses 10, used by 0

### Row 2

- [TypeScript file `app/src/client.ts`](src/client~2ets.md) · No description in the code. · uses 1, used by 1
- [TypeScript file `app/src/dyn.ts`](src/dyn~2ets.md) · No description in the code. · uses 0, used by 1
- [TypeScript file `app/src/forecast.ts`](src/forecast~2ets.md) · No description in the code. · uses 1, used by 1
- [TypeScript file `app/src/images.ts`](src/images~2ets.md) · No description in the code. · uses 1, used by 1
- [TypeScript file `app/src/links.ts`](src/links~2ets.md) · No description in the code. · uses 0, used by 1
- [TypeScript file `app/src/local.ts`](src/local~2ets.md) · No description in the code. · uses 0, used by 1

### Row 3

- [TypeScript file `app/src/mail.ts`](src/mail~2ets.md) · No description in the code. · uses 1, used by 1
- [TypeScript file `app/src/notes.ts`](src/notes~2ets.md) · No description in the code. · uses 0, used by 1
- [TypeScript file `app/src/repo.ts`](src/repo~2ets.md) · No description in the code. · uses 1, used by 1
- [TypeScript file `app/src/svg.ts`](src/svg~2ets.md) · No description in the code. · uses 0, used by 1
