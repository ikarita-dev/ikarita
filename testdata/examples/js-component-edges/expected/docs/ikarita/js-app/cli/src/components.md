---
type: Part
title: "folder cli/src/components"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Vue app `cli`](../../cli.md) › [folder `cli/src`](../src.md) › folder `cli/src/components`

# folder `cli/src/components`

- Kind: folder
- Code: [`cli/src/components/Hello.vue`](../../../../../cli/src/components/Hello.vue)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Vue component `cli/src/App.vue`](+a+pp~2evue.md) · exact · 1 relation of a part inside · [`cli/src/App.vue:4`](../../../../../cli/src/App.vue#L4)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  js_app__cli__src___Pa_Ppp_T2evue["Vue component App.vue"]
  js_app__cli__src__components["folder components"]:::this
  js_app__cli__src___Pa_Ppp_T2evue --> js_app__cli__src__components
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app__cli__src___Pa_Ppp_T2evue["Vue component App.vue"]:::outside
  subgraph js_app__cli__src__components ["folder components"]
    js_app__cli__src__components___Ph_Pello_T2evue["Vue component Hello.vue"]
  end
  js_app__cli__src___Pa_Ppp_T2evue --> js_app__cli__src__components___Ph_Pello_T2evue
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Vue component `cli/src/components/Hello.vue`](components/+h+ello~2evue.md) · A greeting for the person. · uses 0, used by 1
