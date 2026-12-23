---
type: Spec
title: "ikarita spec 25a — component files: Vue, Svelte and Astro files read by the TypeScript and JavaScript reader"
description: "How 0.1.0-alpha.12 reads .vue, .svelte and .astro files: a small block scanner gives their script blocks to the existing TypeScript and JavaScript parser with the same lines, the part and its word, the imports to and from component files, the aliases of Nuxt, SvelteKit, Vue CLI and Laravel, the description rule, the template preview, the hook and CI lines and the skill. The first of two files on 0.1.0-alpha.12 (issue 12)."
tags: [ikarita, spec, alpha-12]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-23T23:53:30+09:00" }
---

This file is the first of two files on `0.1.0-alpha.12`. It is a draft
for the lead. [25b](/spec/25b-component-pages.md) has the words Vue app
and Svelte app, the pages of Nuxt, what stays out, the data, the
examples, the tests, the order of work and the open questions. The
proposed rows D376 to D387 are at the end of 25b.

**The goal** (issue 12): a Vue, Nuxt, Svelte or Astro app gets a useful
map. Today each `.vue`, `.svelte` and `.astro` file is only counted in
"Languages that the map cannot read" (19a, D209). A Nuxt app with 38
`.vue` files then has almost no parts, and a person cannot answer the four
questions about it.

**Not in this release:** the template (the markup) of a component; the
components and functions that a framework imports with no import line;
the routes of Vue Router in code; the configuration of a framework in
code (25b, "What stays out"). **Moved to `0.1.0-alpha.13`**
([26a](/spec/26a-nuxt-routes-calls-copies.md)): the server routes of
Nuxt, the new request names and the calls lines of Nuxt, and the copies
of third-party libraries (issue 11).

# The parser: a block scanner, no new grammar

**(D376)** The reader finds the script blocks of a component file with
its own small scanner (about 250 lines of Rust in `reader-js`). It gives
the script to the TypeScript and JavaScript parser of today (19a). It
adds no library.

The comparison, checked on crates.io on 2026-12-19:

| Way | Crate, version, date | Licence | Needs | Risk |
| --- | --- | --- | --- | --- |
| Grammar for Vue | `tree-sitter-vue-next` 0.1.0, 2026-03-07, one release, a fork by one person | MIT | `tree-sitter-language` 0.1 | the older `tree-sitter-vue` 0.0.3 needs `tree-sitter` 0.20 and cannot load in 0.26 |
| Grammar for Svelte | `tree-sitter-svelte-ng` 1.0.2, 2024-09-08 | MIT | `tree-sitter-language` 0.1 | no release for two years |
| Grammar for Astro | `tree-sitter-astro-next` 0.1.1, 2026-02-14, one release by one person | MIT or Apache-2.0 | `tree-sitter-language` 0.1.7 | young |
| Block scanner | none | the licence of ikarita | nothing | the rules below, which are the rules of the compilers |

All three grammars build on `tree-sitter-language` 0.1 and name no Rust
version, so Rust 1.89 (D208) is not the problem. The reasons for the
scanner:

1. **A grammar does not read the script.** Each grammar gives the content
   of `<script>` as raw text, for an injection of JavaScript. The reader
   must still give that text to the TypeScript parser.
2. **The rules of the blocks are small and exact.** The compilers of Vue,
   Svelte and Astro end a script block at the first `</script`, as HTML
   does for raw text. The scanner follows the same rule.
3. **16d asks for a reason that a small file cannot meet.** Three
   grammars add C code with external scanners to the parse child, about
   0.3 to 1 MB to the binary (approximate: not measured), and three
   upstreams that can stop.
4. **The lines stay exact with no table** (below, "The lines").

## The blocks

The scanner reads the file from its start. It knows a comment
`<!-- … -->`, a start tag `<name …>` (quoted attribute values can hold
`>`), and an end tag `</name>`. A `<` that is not followed by a letter,
`/` or `!` is text.

| File | Script blocks | How the scanner finds them |
| --- | --- | --- |
| `.vue` | each `<script>` at the root: `<script>` and `<script setup>` | At the root, a `<script>`, a `<style>` and each custom block (`<i18n>`, `<docs>`) is raw text up to its first end tag of the same name. A `<template>` ends at its matching `</template>`: the scanner counts the `<template` and `</template>` tags inside it (a template holds `<template v-if>`). A `<template>` with a `lang` other than `html` (Pug) is raw text up to the first `</template>`. |
| `.svelte` | each `<script>` at the root of the markup: the instance script and the module script (`<script context="module">`, `<script module>`) | At the root, a `<script>` and a `<style>` are raw text up to their first end tag. Each other element at the root ends at its matching end tag: the scanner counts only the tags of the same name. A void element (`<br>`, `<input>`) and a tag that ends with `/>` hold nothing. |
| `.astro` | the frontmatter, and each `<script>` of the template, at any depth | The frontmatter: after a byte order mark and empty lines, the first line is `---` (spaces after it are allowed); the block ends at the next line that is `---`. Each `<script>` after it is raw text up to its first `</script`. |

- **A script with a type that is not code is not a block:** a `type`
  other than `module`, `text/javascript`, `application/javascript` or
  `text/typescript` (for example `application/ld+json`). A script with
  `src` and no content is not a block either.
- **`src` on a root script of Vue** (`<script src="./cart.ts">`) gives
  one import of that path, at the line of the tag.
- **A block with no end** (no `</script>`, no closing `---`) runs to the
  end of the file. The file is then read in part: the entry
  `JavaScript and TypeScript files that the map reads only in part`
  (D229).
- **Known limits, by design:** a `{a<b}` in the root markup of Svelte, or
  a `</template>` in a text of a Vue template, can end an element early.
  Both are rare. The examples hold one case of each, so that a change of
  the behaviour is seen.

## The language of a block

**(D378)**

| Attribute | Grammar |
| --- | --- |
| `lang="ts"` or `lang="typescript"` (Vue, Svelte) | TypeScript |
| `lang="tsx"` (Vue) | TSX |
| `lang="jsx"`, no `lang`, `lang="js"` or `lang="javascript"` | JavaScript, with the second parse in TSX of 19a for a file with an error |
| any block of an `.astro` file | TypeScript (Astro reads TypeScript in each block) |
| another `lang` (`coffee`, `livescript`) | the block is not read |

- **One grammar for the file.** When two blocks of a file have different
  grammars (a rare Svelte file), the reader uses TypeScript for both.
  Vue refuses two root scripts with different languages.
- **A block that is not read** gives the entry
  `scripts of component files in a language that the map cannot read`,
  with the place of the tag. The file is still a part.

## The lines

**(D377)** The reader gives the parser **one text with the same bytes
as the file**: each byte outside the script blocks becomes a space,
except `\n` and `\r`, which stay. The bytes of the tags also become
spaces. So:

- each line and each byte of a node is the line and the byte of the
  file, with no table: an import on line 14 of `Cart.vue` is on line 14
  of the text;
- the blocks of one file (Vue `<script>` and `<script setup>`; Svelte
  module and instance; Astro frontmatter and scripts) are one program,
  so their imports, calls and descriptions use the code of today;
- a UTF-8 character outside the blocks becomes several spaces, so the
  text stays valid UTF-8.

The limits of 19a apply to the file: 4 MiB, the rule of a minified file,
the rule of a generated file (its first 5 lines). The token limit
(500 000) counts the tokens of the masked text. tree-sitter skips the
spaces of a template at about the speed of a read (25b, "Size and
speed").

# The part

**(D379)** A component file that the reader keeps is a part, as a code
file is (19b):

| Field | Value |
| --- | --- |
| kind | `js-file` (no new kind) |
| role | `inside` |
| word | `Vue component`, `Svelte component` or `Astro component` |
| stable name | `js-file:<path>`, for example `js-file:app/pages/orders/[id].vue` |
| label | the name of the file, with its extension: `Cart.vue`, `+page.svelte`, `index.astro` |
| `code` | the file, line null |
| `ownFiles` | the file |

- **The word** is the word of the framework for such a file. A Nuxt page
  and an Astro page are components too; their page item (25b) says that
  they are pages.
- **The rules of 19b hold:** a component in a folder that 19b leaves out
  (`tests/`, `stories/`, `examples/`, `dist/`) is left out with that
  reason. The one-time helper rule (D223) and the limit of 20 000 kept
  files count component files as code files.
- **A folder part** gets its `code` from its index file, else from its
  first kept file in byte order (19b). A component file now counts
  there, so a folder that holds only `.vue` files is a folder part.
- **A component file of no App** counts as a loose file: the entry
  `JavaScript and TypeScript files outside a package and a website`
  (19a). Its text does not change.
- **The core** removes `Astro`, `Svelte` and `Vue` from its table of
  languages that no reader reads (`crates/core/src/not_read.rs`, D230):
  "a language whose reader comes later leaves the table with that
  reader".
- **The entry `imports in Vue, Svelte and Astro files` goes away** (19a,
  19c).

# The imports

## Imports from a component file

They follow 19c, as for a code file. So the main relations need no new
rule: `<script setup>`, Vue 2 `components: { … }`, Svelte and Astro
import each component that the file uses.

## Imports of a component file

**(D380)** An import that finds a component file is a relation, as an
import of a code file is (`Target::Component` becomes a file target). So
`src/main.ts` → `src/App.vue`, and `src/router/index.ts` → each view that
it loads with `() => import("../views/Home.vue")`.

**An import with no extension.** Vue CLI and Nuxt 2 (webpack) find
`./Cart` as `./Cart.vue`; Vite refuses it. The file of a path (19c) adds
two last tries, after each try of today: `<path>.vue`, then
`<path>/index.vue`. This is not a guess: each earlier try failed, so the
import cannot mean another file.

## The aliases of frameworks

**(D381)** Some frameworks give an alias in a file that git ignores
(`.nuxt/tsconfig.json`, `.svelte-kit/tsconfig.json`) or in code. Today
`~/x`, `@/x` and `$lib/x` give the entry `imports of a name that no
package.json declares`, and `#imports` gives `imports of a file that the
repository does not hold`, also in `.ts` files. The reader now applies
the fixed default of the framework, **only after the `paths` of
`tsconfig.json` and `jsconfig.json` (19c) gave no match**:

| App | Name | Target |
| --- | --- | --- |
| word `Nuxt app` | `~/x`, `@/x` | `x` in the source folder of Nuxt (25b, "The source folder") |
| word `Nuxt app` | `~~/x`, `@@/x` | `x` in the App folder |
| word `Nuxt app` | `#x` that `imports` of the `package.json` does not hold (`#imports`, `#app`, `#components`, `#build/…`) | a module of the framework: no relation, no entry |
| word `SvelteKit app` | `$lib`, `$lib/x` | `src/lib`, `src/lib/x` |
| word `SvelteKit app` | `$app/…`, `$env/…`, `$service-worker` | a module of the framework: no relation, no entry |
| names `@vue/cli-service` | `@/x` | `src/x` |
| names `laravel-vite-plugin` | `@/x` | `resources/js/x` |

- Each target is a path; the file of the path (19c) then finds the file.
  The relation is exact (D224): each row is the default of the tool, and
  `@/` or `~/` can never be a package name.
- A changed default (`srcDir`, `kit.files.lib`, an alias in
  `vite.config.ts`) is not read. Such an import gives the entry of today.

# The description

**(D382)** The description of a component file:

1. **The file comment of its first script block**, in the order of the
   file (Astro: the frontmatter), by the rules of 19b, of the comment
   after the imports (D356). The masked
   text makes this the code of today.
2. **Else, an HTML comment `<!-- … -->` that is the first thing in the
   file** (after a byte order mark and empty lines). Its text is the text
   between the markers, each line trimmed. A comment of a tool or a
   licence (19b, step 1) does not count.

Rule 2 serves a template-only component: an empty script is not safe in
each version (an old Vue 2 build can fail on a `<script>` with no
`export default`), and the compilers of Vue and Svelte drop an HTML
comment at the top. An Astro file keeps such a comment in the page that
it serves, so the skill tells agents to use the frontmatter there (an
empty `---` block is valid). The reader never makes a text from a name
(D52).

## The template view (removed)

**No longer true from `0.1.0-alpha.19`** (D590, D591): there is no template view and
no preview. This section is the record of the old releases.

- **The templates of 23a do not change.** A component file follows the
  template of `ikarita.toml`, inside its first script block. A custom
  template is a JavaScript comment (D353), so it fits there.
- **The proposed part** (D351) counts a component file as a JavaScript
  or TypeScript file part.
- **The preview** (23a; 23b, "The top of a file") must show the comment
  inside the block, not above `<script setup lang="ts">`. The answer of
  `GET /top/<stable name>` gets the field `above`: the number of first
  lines of its list that come before the place of the comment (the lines
  up to the start tag of the first script block, or the first `---`;
  else 0). The page draws those lines, then the added lines, then the
  rest: about 150 bytes of the page. With no script block, the preview
  shows `<!-- {description} -->` at line 1 for Vue and Svelte, and
  `---`, the comment and `---` for Astro.

## The hook, CI and AGENTS.md (replaced)

**No longer true from `0.1.0-alpha.19`** (D590, D591): each line names `ikarita
describe` ([10b](/spec/10b-commands-map-check.md)), for each language.
This section is the record of the old releases.

The line of D354 names the place in the file:

| File | Line |
| --- | --- |
| `.vue`, `.svelte` with a script block | `ikarita: no description: src/components/Cart.vue. Write it at the top of its first <script> block, as ikarita.toml says.` |
| `.vue`, `.svelte` with no script block | `ikarita: no description: src/components/Badge.vue. Write it in an HTML comment on the first line of the file.` |
| `.astro` | `ikarita: no description: src/pages/index.astro. Write it at the top of its --- block, as ikarita.toml says.` |

The block of `AGENTS.md` (D355, after a template) gets one sentence:
`In a .vue, .svelte or .astro file, write it at the top of the first
script block (Astro: the --- block).`

## The skill (replaced)

**No longer true from `0.1.0-alpha.19`** (D590, D591): the skill has one way for each
language ([15](/spec/15-skill.md)). This section is the record of the old
releases.

The bullet of TypeScript and JavaScript in "Write a missing description"
(15, as alpha.10 writes it) gets this text after it. The skill stays at
most 100 lines: the text replaces the sentence on a language that the
map does not read yet, which then names only Ruby, Python and PHP.

```markdown
- Vue, Svelte or Astro file: the same comment, at the top of the first
  `<script>` block (Astro: inside the `---` lines at the top; add them
  when the file has none). A `.vue` or `.svelte` file with no script:
  an HTML comment `<!-- … -->` on its first line. Do not add a script
  block only for the description.
```

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D376 | The parser |
| D377 | The lines |
| D378 | The language of a block |
| D379 | The part |
| D380 | Imports of a component file |
| D381 | The aliases of frameworks |
| D382 | The description; the template view; the hook; the skill |

# Related

- [Component files: words, Nuxt pages, data and tests](/spec/25b-component-pages.md)
- [Nuxt server routes, calls and copies (alpha.13)](/spec/26a-nuxt-routes-calls-copies.md)
- [The TypeScript and JavaScript reader](/spec/19a-js-reader.md)
- [The parts inside an App](/spec/19b-js-inside.md)
- [The imports](/spec/19c-js-imports.md)
- [Description templates](/spec/23a-description-templates.md)
- [The local server](/spec/23b-local-server.md), [the skill](/spec/15-skill.md), [the libraries](/spec/16d-libraries.md)
