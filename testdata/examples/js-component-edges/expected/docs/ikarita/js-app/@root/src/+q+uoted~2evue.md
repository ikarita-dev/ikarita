---
type: Part
title: "Vue component src/Quoted.vue"
description: "A text that holds an end tag of a script."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Vue app `edges`](../../@root.md) › [folder `src`](../src.md) › Vue component `src/Quoted.vue`

# Vue component `src/Quoted.vue`

- Kind: Vue component
- Code: [`src/Quoted.vue`](../../../../../src/Quoted.vue)

## What it does

> A text that holds an end tag of a script.

## Entry points and pages

None.

## Uses

- [Vue component `src/Pug.vue`](+p+ug~2evue.md) · exact · import · [`src/Quoted.vue:8`](../../../../../src/Quoted.vue#L8)

Indirect: 1 more part, through the parts above.

## Used by

- [Svelte component `src/Bom.svelte`](+b+om~2esvelte.md) · exact · import · [`src/Bom.svelte:4`](../../../../../src/Bom.svelte#L4)
- [JavaScript file `src/main.js`](main~2ejs.md) · exact · import · [`src/main.js:3`](../../../../../src/main.js#L3)

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__src___Pb_Pom_T2esvelte["Svelte component Bom.svelte"]
  js_app___Aroot__src___Pp_Pug_T2evue["Vue component Pug.vue"]
  js_app___Aroot__src___Pq_Puoted_T2evue["Vue component Quoted.vue"]:::this
  js_app___Aroot__src__main_T2ejs["JavaScript file main.js"]
  js_app___Aroot__src___Pb_Pom_T2esvelte --> js_app___Aroot__src___Pq_Puoted_T2evue
  js_app___Aroot__src___Pq_Puoted_T2evue --> js_app___Aroot__src___Pp_Pug_T2evue
  js_app___Aroot__src__main_T2ejs --> js_app___Aroot__src___Pq_Puoted_T2evue
  classDef this stroke-width:3px
```
