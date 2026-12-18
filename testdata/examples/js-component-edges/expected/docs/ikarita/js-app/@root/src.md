---
type: Part
title: "folder src"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Vue app `edges`](../@root.md) › folder `src`

# folder `src`

- Kind: folder
- Code: [`src/Bom.svelte`](../../../../src/Bom.svelte)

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

This part has 10 parts inside, 0 related parts outside and 15 relations.

```mermaid
flowchart TB
  subgraph js_app___Aroot__src ["folder src"]
    js_app___Aroot__src___Pb_Pom_T2esvelte["Svelte component Bom.svelte"]
    js_app___Aroot__src___Pc_Part_T2evue["Vue component Cart.vue"]
    js_app___Aroot__src___Pc_Prlf_T2evue["Vue component Crlf.vue"]
    js_app___Aroot__src___Pe_Parly_T2evue["Vue component Early.vue"]
    js_app___Aroot__src___Pl_Patin_T2evue["Vue component Latin.vue"]
    js_app___Aroot__src___Po_Ppen_T2evue["Vue component Open.vue"]
    js_app___Aroot__src___Pp_Pug_T2evue["Vue component Pug.vue"]
    js_app___Aroot__src___Pq_Puoted_T2evue["Vue component Quoted.vue"]
    js_app___Aroot__src__logic_T2ets["TypeScript file logic.ts"]
    js_app___Aroot__src__main_T2ejs["JavaScript file main.js"]
  end
  js_app___Aroot__src___Pb_Pom_T2esvelte --> js_app___Aroot__src___Pq_Puoted_T2evue
  js_app___Aroot__src___Pc_Part_T2evue --> js_app___Aroot__src__logic_T2ets
  js_app___Aroot__src___Pc_Prlf_T2evue --> js_app___Aroot__src___Pe_Parly_T2evue
  js_app___Aroot__src___Pe_Parly_T2evue --> js_app___Aroot__src___Pc_Prlf_T2evue
  js_app___Aroot__src___Po_Ppen_T2evue --> js_app___Aroot__src___Pc_Part_T2evue
  js_app___Aroot__src___Pp_Pug_T2evue --> js_app___Aroot__src__logic_T2ets
  js_app___Aroot__src___Pq_Puoted_T2evue --> js_app___Aroot__src___Pp_Pug_T2evue
  js_app___Aroot__src__main_T2ejs --> js_app___Aroot__src___Pb_Pom_T2esvelte
  js_app___Aroot__src__main_T2ejs --> js_app___Aroot__src___Pc_Part_T2evue
  js_app___Aroot__src__main_T2ejs --> js_app___Aroot__src___Pc_Prlf_T2evue
  js_app___Aroot__src__main_T2ejs --> js_app___Aroot__src___Pe_Parly_T2evue
  js_app___Aroot__src__main_T2ejs --> js_app___Aroot__src___Pl_Patin_T2evue
  js_app___Aroot__src__main_T2ejs --> js_app___Aroot__src___Po_Ppen_T2evue
  js_app___Aroot__src__main_T2ejs --> js_app___Aroot__src___Pp_Pug_T2evue
  js_app___Aroot__src__main_T2ejs --> js_app___Aroot__src___Pq_Puoted_T2evue
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [JavaScript file `src/main.js`](src/main~2ejs.md) · The start of the odd files: it loads each one. · uses 8, used by 0

### Row 2

- [Svelte component `src/Bom.svelte`](src/+b+om~2esvelte.md) · A file with a byte order mark. · uses 1, used by 1
- [Vue component `src/Open.vue`](src/+o+pen~2evue.md) · A script with no end tag. · uses 1, used by 1
- [Vue component `src/Quoted.vue`](src/+q+uoted~2evue.md) · A text that holds an end tag of a script. · uses 1, used by 2

### Row 3

- [Vue component `src/Cart.vue`](src/+c+art~2evue.md) · No description in the code. · uses 1, used by 2
- [Vue component `src/Crlf.vue`](src/+c+rlf~2evue.md) · A file with the line ends of Windows. · uses 1, used by 2
- [Vue component `src/Early.vue`](src/+e+arly~2evue.md) · A text in the template that ends it early. · uses 1, used by 2
- [Vue component `src/Latin.vue`](src/+l+atin~2evue.md) · No description in the code. · uses 0, used by 1
- [Vue component `src/Pug.vue`](src/+p+ug~2evue.md) · A template in Pug. · uses 1, used by 2
- [TypeScript file `src/logic.ts`](src/logic~2ets.md) · The logic of the cart button, kept out of its component. · uses 0, used by 2
