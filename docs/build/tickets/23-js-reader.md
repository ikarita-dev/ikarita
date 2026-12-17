---
type: Ticket
title: "The TypeScript and JavaScript reader"
description: "Builds the reader of TypeScript and JavaScript for 0.1.0-alpha.5: packages and plain websites as Apps, folders and files inside, the imports between them, and the line from a Worker to the website that it serves."
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["22"]
x-ikarita-milestone: "0.1.0-alpha.5"
tags: [ikarita, build, alpha-5]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-17T13:06:52+09:00" }
---

## Question

Build the reader `js` (D213, D220 to D229), so that a repository of
TypeScript or JavaScript has a map, and a Worker has a line to its website.

This is step 23 of [the build order](/spec/16c-build-order.md).

## Spec files

- [The reader](/spec/19a-js-reader.md) (`19a`)
- [The parts inside an App](/spec/19b-js-inside.md) (`19b`)
- [The imports](/spec/19c-js-imports.md) (`19c`)
- [The website that a Worker serves](/spec/19d-served-website.md) (`19d`)
- [The examples](/spec/19e-js-examples.md) (`19e`)
- [The Wrangler reader](/spec/06a-wrangler-reader.md) (`06a`)

## Blocked by

- [The parse in a child process](/build/tickets/22-parse-in-a-child-process.md)
- The five roles in the model, the core and the page (D204), with "What the
  reader needs" of `19d`.

## Order of work

The reader starts only after the branch `feat/five-roles` is merged into
`development`. Until then, only the spec changes.

## Slices

Each slice ends with green checks and a commit.

1. **The shared parser of JSON.** Move it from the Wrangler reader to a
   small crate. No fact changes.
2. **The Apps.** The crate `crates/reader-js`, the manifests, the words,
   the outputs, the tags, the entries. `js-one-package`, `js-workspace`,
   `js-root-with-nothing-left`, `js-plain-website`, `js-program-no-package`,
   `js-worker-no-package`, `js-words`, `js-hostile-configuration`,
   `js-component-files`, `mixed-tools-only`, `mixed-same-folder`.
3. **The parse child and the imports.** The scan of the tokens, the two
   grammars, the resolution. `js-imports`, `js-tsconfig-paths`,
   `js-package-names`, `js-read-in-part`, the limits.
4. **Inside.** What is left out, the helpers, the descriptions.
   `js-left-out`, `js-one-time-helper`, `js-folders`, `js-descriptions`.
5. **The served website.** The fact of the Wrangler reader and the join:
   `served-folder` (exact), and `served-folder-above` (approximate) when the
   served folder is not in the tree and the website above it contains
   another website (D225).
   `mixed-worker-website`, `mixed-worker-website-cases`.
6. **A large folder.** A test with a folder of 150 code files: the time to
   draw its level, and a picture in both themes that a person can read.
   Real folders have up to 146 files.
7. **The measures.** The time, the memory and the size of the binary, in
   this ticket. The map of this repository, made again.

## Acceptance

The line of step 23 in `16c`.

## Checks

- the checks of step 23 in [`16c`](/spec/16c-build-order.md);
- the test of the folder with 150 files (slice 6).

## Expected files

Each expected file of the examples of `19e`.

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [What role does each part have?](/wayfinder/tickets/16-what-role-does-each-part-have.md)
