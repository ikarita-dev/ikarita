---
type: Audit
title: "December 2026 audit, 1e: Browser measurements on public apps"
description: "The first picture, clicks and memory of the start and densest levels of 11 public app maps, and the work that the page repeats during a change of view."
tags: [ikarita, audit, performance]
---

# Scope and method

The audit measures the file pages of ikarita 0.1.0-alpha.16 at
`50d43b17`. The public repositories, revisions, page sizes, part counts
and relation counts are in [1e-inputs](1e-inputs.md). The measurements
use the final saved pages with `--since HEAD~10`. Each page has 161,929
bytes of style and script.

The method and computer are those of [1a](1a-page.md). Playwright 1.66.0
runs headless Chromium 160.0.8195.19, on Linux x86-64 (Intel Core Ultra 5
226V), in a window of 1440 × 900 px, on ink, with motion on and offline.

For each app, open its start position and the level with the largest
sum of the number of boxes and the number of lines in the structure
view. The sum includes the box of the open part and the boxes of
related parts outside the level. It excludes boxes and lines that
show only in the change view. This rule selects one dense level per app.

For each position, use five new browser loads at normal speed and five
more with the CPU rate set to 4. The tool checks the number of boxes
and lines against the snapshot, and checks that each load has a new
time origin. All 220 loads completed. The checks of the page errors
and additional requests passed.

The first-picture time starts at `responseEnd` of the navigation and
ends at the first animation frame after the first box appears in the
SVG. The click time ends at the next animation frame after the click.
It measures the work before that frame. The time to show the picture
on the screen or to complete its 200 ms motion (D292) can be longer.

The `example-fleet` limits of [12g](../../spec/12g-page-grounds-tests.md)
apply to its specified measurements. Each delivery has its code limit
of 180,000 bytes (D336). The measurements of these larger maps give
reference values for the audit. 12g has no separate time or browser
memory limit for them.

# Time of the picture and of the clicks

All times in this table are medians in milliseconds. The first picture
has five samples at each speed, view changes have 15 samples (three
directions), selections have ten samples and zoom has five samples.
The start also has ten samples of level changes (open the first child
and return home). N means that the tool did not measure this action at
the dense position. The zoom measure is the click on `+`.

The position is the stable name of the open part, or the default start
of the page. For astro.build the start opens `js-app:.`. For the other
apps the start is level 1.

| App | Position | Boxes | Lines | First | First (4× CPU rate) | View | Level | Selection | Zoom |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| vaultwarden | Start | 3 | 2 | 50.9 | 158.6 | 4.3 | 12.8 | 6.7 | 0.4 |
| vaultwarden | `module:vaultwarden::db::models` | 33 | 108 | 66.9 | 187.7 | 6.0 | N | 8.5 | 0.4 |
| gitea | Start | 13 | 12 | 93.0 | 344.8 | 4.2 | 13.2 | 8.3 | 0.4 |
| gitea | `go-module:.` | 411 | 3,839 | 212.7 | 863.8 | 128.0 | N | 21.6 | 0.5 |
| umami | Start | 5 | 4 | 103.5 | 339.1 | 7.3 | 14.6 | 18.4 | 0.5 |
| umami | `js-folder:src/components/hooks/queries` | 109 | 405 | 125.9 | 431.6 | 23.9 | N | 25.0 | 0.5 |
| uptime-kuma | Start | 75 | 74 | 84.4 | 293.1 | 11.4 | 16.5 | 15.1 | 0.4 |
| uptime-kuma | `js-folder:server/notification-providers` | 184 | 368 | 110.7 | 364.2 | 21.5 | N | 17.3 | 0.7 |
| elk | Start | 4 | 2 | 65.6 | 187.5 | 4.5 | 9.2 | 11.3 | 0.4 |
| elk | `js-folder:app/composables` | 37 | 33 | 61.2 | 209.3 | 5.7 | N | 7.1 | 0.4 |
| chat-ui | Start | 7 | 5 | 99.9 | 361.1 | 4.6 | 13.4 | 12.4 | 0.5 |
| chat-ui | `js-folder:src/lib/server` | 81 | 429 | 112.5 | 450.0 | 14.9 | N | 15.3 | 0.4 |
| astro.build | Start | 3 | 1 | 55.5 | 169.2 | 3.9 | 10.4 | 10.1 | 0.5 |
| astro.build | `js-folder:src/components` | 47 | 50 | 61.9 | 196.7 | 8.2 | N | 6.8 | 0.4 |
| mastodon | Start | 5 | 5 | 137.9 | 542.6 | 5.7 | 14.8 | 26.1 | 0.4 |
| mastodon | `ruby-folder:app/models` | 165 | 972 | 175.2 | 730.4 | 28.5 | N | 18.1 | 0.5 |
| sink | Start | 6 | 3 | 87.0 | 311.2 | 3.3 | 13.8 | 5.6 | 0.4 |
| sink | `js-folder:src/components/charts` | 101 | 234 | 105.2 | 374.9 | 14.5 | N | 10.0 | 0.4 |
| lemmy | Start | 3 | 1 | 74.4 | 287.0 | 5.2 | 14.2 | 9.3 | 0.5 |
| lemmy | `module:lemmy_db_schema::source` | 80 | 397 | 97.5 | 357.3 | 15.1 | N | 10.1 | 0.4 |
| cf-mcp | Start | 9 | 2 | 68.4 | 221.4 | 4.9 | 10.0 | 9.4 | 0.5 |
| cf-mcp | `js-folder:packages/mcp-common/src` | 49 | 159 | 82.0 | 280.1 | 8.0 | N | 6.9 | 0.4 |

The normal first-picture medians range from 50.9 ms to 212.7 ms. With
the CPU rate set to 4 they range from 158.6 ms to 863.8 ms. The start of
Mastodon has five boxes, five lines and a page of 9.54 MB. Its first
picture takes 137.9 ms at normal speed and 542.6 ms with the slower CPU.
The dense Gitea level has more than 3,800 lines, and has the longest
first-picture time of the measured positions.

The change of view in Gitea's dense level has a median of 128.0 ms,
and the other medians for view changes are at most 28.5 ms. See F3 below
for a check of the work in those view changes. Each zoom median is
below 1 ms, but the measurement ends at the next frame, before it
can establish when the new picture is on the screen.

# Memory

These are medians of the five normal runs, after the first picture
and before the clicks, without forced garbage collection. The browser
process tree has six processes in each sample. Its proportional set
size (PSS) includes browser startup memory. It is a sample at one time
and has no blank-page subtraction. V8 memory values are from
`Runtime.getHeapUsage`. The DOM node count is from
`Memory.getDOMCounters`. See the measure definitions in [1a](1a-page.md).

All memory values are in MB (1 MB is 1,000,000 bytes), to one decimal
place. Used and total refer to the V8 JavaScript heap. Embedder and
backing are the separate values of V8. DOM nodes is a count.

| App | Position | PSS | Used | Total | Embedder | Backing | DOM nodes |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| vaultwarden | Home | 209.1 | 2.8 | 5.8 | 2.4 | 0.5 | 353 |
| vaultwarden | Dense | 215.3 | 2.7 | 6.4 | 4.6 | 0.5 | 1,577 |
| gitea | Home | 253.6 | 10.0 | 16.6 | 2.7 | 4.8 | 602 |
| gitea | Dense | 345.4 | 8.6 | 17.4 | 71.3 | 6.5 | 31,938 |
| umami | Home | 257.8 | 11.0 | 18.2 | 2.4 | 8.9 | 358 |
| umami | Dense | 274.1 | 9.2 | 18.2 | 12.3 | 9.1 | 5,130 |
| uptime-kuma | Home | 233.0 | 5.5 | 10.3 | 6.6 | 1.7 | 2,818 |
| uptime-kuma | Dense | 244.2 | 5.0 | 10.6 | 14.6 | 1.8 | 6,626 |
| elk | Home | 213.9 | 4.2 | 7.7 | 2.3 | 0.7 | 347 |
| elk | Dense | 217.8 | 3.1 | 7.9 | 3.8 | 0.7 | 1,236 |
| chat-ui | Home | 249.1 | 7.5 | 15.5 | 2.6 | 6.2 | 437 |
| chat-ui | Dense | 261.4 | 9.1 | 15.5 | 11.1 | 6.3 | 4,510 |
| astro.build | Home | 211.5 | 3.2 | 6.4 | 2.4 | 1.0 | 252 |
| astro.build | Dense | 216.2 | 3.8 | 6.1 | 4.0 | 1.0 | 1,415 |
| mastodon | Home | 287.3 | 19.3 | 31.5 | 2.4 | 9.6 | 361 |
| mastodon | Dense | 315.0 | 15.0 | 32.3 | 20.6 | 10.0 | 9,167 |
| sink | Home | 228.7 | 4.6 | 10.0 | 2.4 | 3.5 | 381 |
| sink | Dense | 238.9 | 5.8 | 10.0 | 9.0 | 3.6 | 3,703 |
| lemmy | Home | 243.8 | 9.2 | 12.7 | 2.6 | 3.5 | 576 |
| lemmy | Dense | 258.4 | 6.7 | 13.7 | 10.8 | 3.6 | 4,453 |
| cf-mcp | Home | 221.1 | 4.4 | 8.2 | 2.6 | 0.8 | 573 |
| cf-mcp | Dense | 226.7 | 3.2 | 8.5 | 6.3 | 0.8 | 2,315 |

The largest PSS median is 345.4 MB, for the dense Gitea level.
The same picture has 31,938 DOM nodes. The embedder heap rises from
2.7 MB at its start to 71.3 MB in the dense picture. The V8 used heap
is lower at the dense position than at the start. The timing of
garbage collection can change this measure.

# F3. Low: a change of view draws the same lines again

## Proof and cause

Gitea gives an example with long view-change times and a small set of changes.
Its level `go-module:.` has 411 boxes and 3,839 lines in structure.
The change view adds two removed lines and marks nine new lines. In
each direction of the view change, the 3,839 common lines have the
same calculated routes. The positions of the boxes are also the same.
The snapshot has no `places.now` for this level. This is also true for
the other 21 positions in the table.

| Direction | Five clicks (ms) | Median (ms) |
| --- | --- | ---: |
| Structure to Change | 142.5, 139.9, 144.0, 149.0, 144.7 | 144.0 |
| Change to Impact | 129.0, 128.0, 117.1, 143.8, 119.6 | 128.0 |
| Impact to Structure | 73.1, 73.0, 74.2, 74.4, 75.1 | 74.2 |

`go` in `crates/view/files/js/main.js` calls `drawMap` on every change
of view. In `level.js`, `drawLevel` builds the lines again and replaces
all children of the SVG. Each `lineGroup` creates five SVG elements
(the group, its title and the three paths for hit testing, the route
and its arrow head). The new drawing creates 19,205 of these elements
for the change view, and 19,195 for each of the other two views. In
each direction, the 19,195 elements of the common lines are made again.

The page must still change the marks, signs and order of the lines.
`paintChange` in `paint.js` also calculates the position of each of
the eleven line signs using the path geometry. `motionSteps` in
`motion.js` calculates path samples only when a route changes. No
common route changes in this input.

## Check of the work in the browser

The audit made an additional check with the Gitea file and the
`example-fleet` file of [1a](1a-page.md). Use the normal Chromium
settings of this item. Open the files at `#open=go-module:.` and
`#open=dir:crates`, respectively, in two separate browsers.
For each file, do three rounds of Structure, Change, Impact and
Structure, with no selected part. Allow 350 ms after each click for
the motion to finish.

Use Playwright `addInitScript` before navigation to count calls of
`createElementNS` for SVG elements, and calls of `getTotalLength`
and `getPointAtLength` on SVG paths. Count writes of the `d`
attribute of a line path already in the document. Make each wrapper
call the original browser method with its given arguments. The file
and its content policy stay as saved.

Before each click, keep the line nodes by their pair of part names.
After each click and its wait, use node identity to count retained
lines, and compare the `d` and `transform` attributes of each
common line's hit path, route and arrow head. Count the groups with
new nodes, the marks and the signs. Make SHA-256 digests of the order
of the line keys, the complete SVG markup and the view tabs. Use the
first picture of each view as its reference.

The table has the counts that were the same in all three rounds.
The count of SVG elements includes the creation of elements for
the boxes and the tree as well as the lines.

| Level | Direction | Common lines | Same geometry | Retained groups | New groups | SVG elements made | Length calls | Point calls |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Gitea | Structure to Change | 3,839 | 3,839 | 0 | 3,841 | 21,359 | 11 | 11 |
| Gitea | Change to Impact | 3,839 | 3,839 | 0 | 3,839 | 21,316 | 0 | 0 |
| Gitea | Impact to Structure | 3,839 | 3,839 | 0 | 3,839 | 21,316 | 0 | 0 |
| Fleet | Structure to Change | 140 | 128 | 0 | 142 | 953 | 33 | 993 |
| Fleet | Change to Impact | 140 | 128 | 0 | 140 | 910 | 24 | 984 |
| Fleet | Impact to Structure | 140 | 140 | 0 | 140 | 910 | 0 | 0 |

Both levels add two removed lines in Change and remove them again
in Impact. In all three rounds Change has eleven marked lines and
eleven signs in Gitea, and nine of each in Fleet. The other two
views have no marks or signs on the lines with no selected part.
All seven comparisons to the earlier picture of the same view
in each file have identical digests for order, SVG and tabs.

The audit also used `Performance.enable` and `Performance.getMetrics`
of the Chromium DevTools Protocol. The differences of the counters
from just before the click to just after the wait measure the work
of the page during this interval. Here are the medians of three
samples. The times are milliseconds.

| Level | Direction | Live line path writes | Layout count | Style count | Layout time | Style time |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Gitea | Structure to Change | 0 | 15 | 17 | 17.9 | 30.9 |
| Gitea | Change to Impact | 0 | 3 | 3 | 13.9 | 19.6 |
| Gitea | Impact to Structure | 0 | 3 | 3 | 14.5 | 19.9 |
| Fleet | Structure to Change | 396 | 66 | 66 | 14.0 | 45.9 |
| Fleet | Change to Impact | 372 | 55 | 55 | 6.6 | 32.1 |
| Fleet | Impact to Structure | 0 | 3 | 3 | 1.6 | 1.4 |

The twelve changed routes of Fleet need 24 path length calls for
their old and new shapes, with 41 samples of each shape. Gitea has
no such work. Its eleven length and point calls on entry to Change
are the calls for its line signs. Both pictures repeatedly create
the SVG elements of all common lines. These measurements give
evidence of that work and the layout counts in its full action.
They do not give the layout time of each individual path operation.
The instrumented times include the work of the observer. A repair
needs fresh measurements with the uninstrumented method of 1a.

## Proposal

Keep the line groups of common lines whose paths, arrow heads and
titles are equal on a change of view in the same level. Add and remove
the lines that show only in the change view. Clear the old marks and
signs and restore the order of the calculated lines before applying
the marks, signs and order of the new view. Use a full drawing on a
change of level. Keep the motion of changed routes, also when the
reader interrupts a motion with another view change.

A repair must preserve the calculated drawing (D91), motion and
reduced motion (D292), selection, hover, keyboard actions, order and
titles of the lines, the fit and the zoom with a card (D331), and
the 180,000-byte limit of each delivery (D336). The benefit to the
reader is a shorter wait to see a different view of the same level.
Measure that benefit on the same Gitea input and check the existing
fleet tests and the pictures of all the examples before and after a
repair. Compare the complete settled drawings, the order, marks and
labels with the original version, and check the cases with a selected
part and an interrupted motion. No repair or measurement of its
benefit was done in this item.
