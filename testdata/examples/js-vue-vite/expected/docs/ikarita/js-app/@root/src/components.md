---
type: Part
title: "folder src/components"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Vite website `shop-front`](../../@root.md) › [folder `src`](../src.md) › folder `src/components`

# folder `src/components`

- Kind: folder
- Code: [`src/components/Badge.vue`](../../../../../src/components/Badge.vue)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Vue component `src/App.vue`](+a+pp~2evue.md) · exact · 1 relation of a part inside · [`src/App.vue:5`](../../../../../src/App.vue#L5)
- [folder `src/views`](views.md) · exact · 1 relation of a part inside · [`src/views/Home.vue:31`](../../../../../src/views/Home.vue#L31)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__src___Pa_Ppp_T2evue["Vue component App.vue"]
  js_app___Aroot__src__components["folder components"]:::this
  js_app___Aroot__src__views["folder views"]
  js_app___Aroot__src___Pa_Ppp_T2evue --> js_app___Aroot__src__components
  js_app___Aroot__src__views --> js_app___Aroot__src__components
  classDef this stroke-width:3px
```

## Inside

This part has 4 parts inside, 2 related parts outside and 3 relations.

```mermaid
flowchart TB
  js_app___Aroot__src___Pa_Ppp_T2evue["Vue component App.vue"]:::outside
  js_app___Aroot__src__views["folder views"]:::outside
  subgraph js_app___Aroot__src__components ["folder components"]
    js_app___Aroot__src__components___Pb_Padge_T2evue["Vue component Badge.vue"]
    js_app___Aroot__src__components___Pc_Part_Pl_Pist_T2evue["Vue component CartList.vue"]
    js_app___Aroot__src__components___Pl_Pegacy_T2evue["Vue component Legacy.vue"]
    js_app___Aroot__src__components___Pt_Pop_Pb_Par_T2evue["Vue component TopBar.vue"]
  end
  js_app___Aroot__src___Pa_Ppp_T2evue --> js_app___Aroot__src__components___Pt_Pop_Pb_Par_T2evue
  js_app___Aroot__src__components___Pc_Part_Pl_Pist_T2evue --> js_app___Aroot__src__components___Pb_Padge_T2evue
  js_app___Aroot__src__views --> js_app___Aroot__src__components___Pc_Part_Pl_Pist_T2evue
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Vue component `src/components/CartList.vue`](components/+c+art+l+ist~2evue.md) · The list of the items in the cart, with their prices. · uses 1, used by 1
- [Vue component `src/components/Legacy.vue`](components/+l+egacy~2evue.md) · No description in the code. · uses 0, used by 0
- [Vue component `src/components/TopBar.vue`](components/+t+op+b+ar~2evue.md) · No description in the code. · uses 0, used by 1

### Row 2

- [Vue component `src/components/Badge.vue`](components/+b+adge~2evue.md) · A small round count on an icon. · uses 0, used by 1
