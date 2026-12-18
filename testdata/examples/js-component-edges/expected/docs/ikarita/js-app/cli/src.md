---
type: Part
title: "folder cli/src"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Vue app `cli`](../cli.md) › folder `cli/src`

# folder `cli/src`

- Kind: folder
- Code: [`cli/src/App.vue`](../../../../cli/src/App.vue)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 3 parts inside, 0 related parts outside and 2 relations.

```mermaid
flowchart TB
  subgraph js_app__cli__src ["folder src"]
    js_app__cli__src___Pa_Ppp_T2evue["Vue component App.vue"]
    js_app__cli__src__main_T2ejs["JavaScript file main.js"]
    js_app__cli__src__components["folder components"]
  end
  js_app__cli__src___Pa_Ppp_T2evue --> js_app__cli__src__components
  js_app__cli__src__main_T2ejs --> js_app__cli__src___Pa_Ppp_T2evue
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [JavaScript file `cli/src/main.js`](src/main~2ejs.md) · The start of the Vue CLI app. · uses 1, used by 0

### Row 2

- [Vue component `cli/src/App.vue`](src/+a+pp~2evue.md) · The frame of the Vue CLI app. · uses 1, used by 1
- [folder `cli/src/components`](src/components.md) · No description in the code. · uses 0, used by 1
