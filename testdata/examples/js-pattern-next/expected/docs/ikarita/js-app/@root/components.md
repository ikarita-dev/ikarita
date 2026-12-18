---
type: Part
title: "folder components"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Next.js app `shop`](../@root.md) › folder `components`

# folder `components`

- Kind: folder
- Code: [`components/Form.tsx`](../../../../components/Form.tsx)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [folder `app`](app.md) · approximate · 1 relation of a part inside · [`components/Form.tsx:5`](../../../../components/Form.tsx#L5)

## Used by

- [folder `app`](app.md) · exact · 2 relations of parts inside · [`app/api/auth/[...all]/route.ts:1`](../../../../app/api/auth/%5B...all%5D/route.ts#L1)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__app["folder app"]
  js_app___Aroot__components["folder components"]:::this
  js_app___Aroot__app --> js_app___Aroot__components
  js_app___Aroot__components -.-> js_app___Aroot__app
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 3 relations.

```mermaid
flowchart TB
  js_app___Aroot__app["folder app"]:::outside
  subgraph js_app___Aroot__components ["folder components"]
    js_app___Aroot__components___Pf_Porm_T2etsx["TypeScript file Form.tsx"]
    js_app___Aroot__components__auth_T2ets["TypeScript file auth.ts"]
  end
  js_app___Aroot__components___Pf_Porm_T2etsx -.-> js_app___Aroot__app
  js_app___Aroot__app --> js_app___Aroot__components___Pf_Porm_T2etsx
  js_app___Aroot__app --> js_app___Aroot__components__auth_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `components/Form.tsx`](components/+f+orm~2etsx.md) · No description in the code. · uses 1, used by 1
- [TypeScript file `components/auth.ts`](components/auth~2ets.md) · No description in the code. · uses 0, used by 1
