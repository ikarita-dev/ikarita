---
type: Part
title: "folder pages"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Nuxt app `people`](../@root.md) › folder `pages`

# folder `pages`

- Kind: folder
- Code: [`pages/-draft.vue`](../../../../pages/-draft.vue)

## What it does

No description in the code.

## Entry points and pages

- Page `/` · [Vue component `pages/index.vue`](pages/index~2evue.md) · [`pages/index.vue`](../../../../pages/index.vue)
- Page `/_` · [Vue component `pages/_.vue`](pages/_~2evue.md) · [`pages/_.vue`](../../../../pages/_.vue)
- Page `/users` · [Vue component `pages/users/index.vue`](pages/users/index~2evue.md) · [`pages/users/index.vue`](../../../../pages/users/index.vue)
- Page `/users/_id` · [Vue component `pages/users/_id.vue`](pages/users/_id~2evue.md) · [`pages/users/_id.vue`](../../../../pages/users/_id.vue)

## Uses

- [folder `components`](components.md) · exact · 1 relation of a part inside · [`pages/index.vue:8`](../../../../pages/index.vue#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__components["folder components"]
  js_app___Aroot__pages["folder pages"]:::this
  js_app___Aroot__pages --> js_app___Aroot__components
  classDef this stroke-width:3px
```

## Inside

This part has 4 parts inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app___Aroot__components["folder components"]:::outside
  subgraph js_app___Aroot__pages ["folder pages"]
    js_app___Aroot__pages___T2ddraft_T2evue["Vue component -draft.vue"]
    js_app___Aroot__pages___U_T2evue["Vue component _.vue"]
    js_app___Aroot__pages__index_T2evue["Vue component index.vue"]
    js_app___Aroot__pages__users["folder users"]
  end
  js_app___Aroot__pages__index_T2evue --> js_app___Aroot__components
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Vue component `pages/-draft.vue`](pages/~2ddraft~2evue.md) · No description in the code. · uses 0, used by 0
- [Vue component `pages/_.vue`](pages/_~2evue.md) · The page for each path that no other page has. · uses 0, used by 0
- [Vue component `pages/index.vue`](pages/index~2evue.md) · The start page: the card of the person who is signed in. · uses 1, used by 0
- [folder `pages/users`](pages/users.md) · No description in the code. · uses 0, used by 0
