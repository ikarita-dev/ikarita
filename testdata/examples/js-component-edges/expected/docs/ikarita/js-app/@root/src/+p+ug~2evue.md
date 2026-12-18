---
type: Part
title: "Vue component src/Pug.vue"
description: "A template in Pug."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Vue app `edges`](../../@root.md) › [folder `src`](../src.md) › Vue component `src/Pug.vue`

# Vue component `src/Pug.vue`

- Kind: Vue component
- Code: [`src/Pug.vue`](../../../../../src/Pug.vue)

## What it does

> A template in Pug.

## Entry points and pages

None.

## Uses

- [TypeScript file `src/logic.ts`](logic~2ets.md) · exact · import · [`src/Pug.vue:10`](../../../../../src/Pug.vue#L10)

## Used by

- [Vue component `src/Quoted.vue`](+q+uoted~2evue.md) · exact · import · [`src/Quoted.vue:8`](../../../../../src/Quoted.vue#L8)
- [JavaScript file `src/main.js`](main~2ejs.md) · exact · import · [`src/main.js:11`](../../../../../src/main.js#L11)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__src___Pp_Pug_T2evue["Vue component Pug.vue"]:::this
  js_app___Aroot__src___Pq_Puoted_T2evue["Vue component Quoted.vue"]
  js_app___Aroot__src__logic_T2ets["TypeScript file logic.ts"]
  js_app___Aroot__src__main_T2ejs["JavaScript file main.js"]
  js_app___Aroot__src___Pp_Pug_T2evue --> js_app___Aroot__src__logic_T2ets
  js_app___Aroot__src___Pq_Puoted_T2evue --> js_app___Aroot__src___Pp_Pug_T2evue
  js_app___Aroot__src__main_T2ejs --> js_app___Aroot__src___Pp_Pug_T2evue
  classDef this stroke-width:3px
```
