---
type: Ticket
title: "The folder map"
description: "Builds the folder map of 0.1.0-alpha.6: the core makes a box for each folder of the repository that holds two or more Apps, a picture for each such folder, the boxes of the path at the top of each picture, and the page draws them; in five slices that each pass all tests."
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["23"]
x-ikarita-milestone: "0.1.0-alpha.6"
tags: [ikarita, build, alpha-6]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-17T23:25:05+09:00" }
---

## Question

Build the folder map (D210 to D212, D250 to D259), so that the first
picture shows the folders of the repository closed, a click opens a
folder as the next picture, and each picture has the boxes of its path at
the top.

This is step 24 of [the build order](/spec/16c-build-order.md). The lead
reviews the spec before the build starts.

## Spec files

- [The folder map: folders, relations and positions](/spec/20a-folder-map.md) (`20a`)
- [The folder map: the layout, the lines and the page](/spec/20b-folder-pictures.md) (`20b`)
- The sections of `07b`, `07c`, `07d`, `08a`, `08b`, `12a` to `12f`,
  `14a` and `02d` that name `20a` or `20b`.

## Blocked by

- [The TypeScript and JavaScript reader](/build/tickets/23-js-reader.md):
  the release `0.1.0-alpha.5`.

## The smallest good release

`0.1.0-alpha.6` is the folder map and nothing else (D213, D259): the
folders of `20a`, their pictures, the layout of `20b` for each picture,
the folder box, its card and its row in the tree, the marks, the
positions, and the tests of the lines. What waits is in `20b`, "What
waits".

## Slices

Each slice ends with `cargo xtask ci` and the browser tests green, and a
commit. Test first.

| # | Slice | What a person sees after it | Risk |
| --- | --- | --- | --- |
| 1 | **The folders in the core.** A module `levels/folders.rs`: the rule of `20a` (candidates, holder, two items, no useless first step) and the names `dir:`. Unit tests on each case of `20a`, and on each example: each App in one place, no folder with fewer than 2 items, the first picture never one folder alone. Nothing uses it yet. | nothing | Low: a pure function of the map data. |
| 2 | **The folder pictures in the core.** The index of the page has the folder nodes; `levels` with folders gives the first picture and one level for each folder (box(x) of `20a`: an outside box is never a folder); the change marks, the inside counts and the reference impact walk of the folders. The committed map keeps the levels with no folders. Tests: the pictures of the examples of `20a`; each level of an App is the same with and without folders; the committed map of each example and of ikarita is the same byte for byte. | nothing yet | Medium: the order of the levels and the change data; the committed map must not move. |
| 3 | **The snapshot 4 and the folder box in the page.** `folders` and the folder levels in the snapshot (14a); `ikarita open` and `share` accept `dir:` names; the page draws a folder box (shape, sign, word, label, items, `N inside ›`), opens a folder as a level, shows folders in the path of the bar and in `document.title`, the tree rows of folder boxes act as parts, the old-link rule and Escape of `20a`. The box of the open part and the frame stay as today for one slice. | the folder map, with the frame of today | Medium to high: a new snapshot version, the positions and old links, the size of the script (measure it). |
| 4 | **The path row, the head and the line "contains".** The places of `20b` for each picture: the path row, the head in place of the box of the open part, the line "contains", the fit up to 1.5, no title on the stage. Check 3 of 08b on the path boxes, the head and the line "contains"; the property test over all examples and over 500 generated pictures (write it first). Every `expected/places.json` changes once: compare the pictures before and after. | the layout of the prototype | Medium: each expected file of the places changes; the geometry near the head. |
| 5 | **The card, the marks, the legend and the words.** The card of a folder, the inside counts on a folder box, the mark of the last path box, the legend of `20b`, the live region, the Tab order. Pictures in ink and paper at 1280 × 800, 1440 × 900, 1920 × 1080 and 390 px, of the first picture and of a folder of ikarita and of `example-fleet`, in the change view and in the impact view. The size of the script and the time of a picture of 150 boxes. | the release | Low: words and looks on a fixed layout. |

Slices 3 and 4 can change places with each other: slice 4 first gives the
new layout with no folder, and keeps the size risk of slice 3 apart.

## Checks

- Each test of `20a` "Tests" and of `20b` "The tests".
- `docs/ikarita/` of ikarita and the committed map of each example do not
  change.
- The size of the style and the script, after each slice (`20b`, "The
  size of the script"): at most 170 000 bytes, or a decision of the lead.
- The first picture of `example-fleet` in less than 300 ms; a picture of
  150 boxes drawn in less than 100 ms (12g).

## Result

Built on the branch `feat/folder-pictures` in the slices 1, 2, 4, 3 and
5, each with `cargo xtask ci` and the browser tests green. The lead
decided the five open questions on the owner's behalf (D250, D257, D259);
the owner confirmed them on 2026-12-17.
The build added D260 to D264: the fonts of the path row and the head and
the room of a sign, the page of `example-fleet` at 460 KB, the style and
the script at 176 KB, the snapshot 4 from the path row, and two small
rules of the page.

The folder map is in the release `0.1.0-alpha.6`, which is prepared and
not published. It adds no crate. The style and the script of a page are
175 978 bytes, and the binary has 12.5 MB. Before the tag, D271 removed the room of a removed row from the structure view and the impact view: `crates/` of `example-shop` goes from 66 % to 82 % in the picture of the site, and `crates/` of `example-fleet` from 56 % to 63 %. A share of `0.1.0-alpha.5`
holds a snapshot 3, and the test of the older shares now locks one, so
the view of `0.1.0-alpha.5` must open it (D263).

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [What role does each part have?](/wayfinder/tickets/16-what-role-does-each-part-have.md)
