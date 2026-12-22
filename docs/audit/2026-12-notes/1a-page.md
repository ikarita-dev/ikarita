---
type: Audit
title: "December 2026 audit, 1a: Page size, speed and memory baseline"
description: "Measurements of the three deliveries, the template view and the example-fleet page of ikarita 0.1.0-alpha.16. Method for the browser measurements of phase 1e."
tags: [ikarita, audit, performance]
---

# Scope and result

The base is `development` at `50d43b17`. The release build reports
`ikarita 0.1.0-alpha.16`. The measurements were made on Linux x86-64
(Intel Core Ultra 5 226V, 8 logical CPUs) on 2026-12-23.

The code of all three deliveries and the template view is within its
size limit. The example page is 200 bytes below its data and HTML limit.
The first picture and the changes of the view, level and selected part
meet the speed limits. The view change in the folder `crates/` is closer
to its limit than these changes in the first picture.

The benchmarks use only the public example `example-fleet` and its
compared point `example-fleet-before`. No request went to a live share
service. The rules are in [12g](../../spec/12g-page-grounds-tests.md),
[16b](../../spec/16b-tests-release.md) and [the decisions](../../decisions.md)
(D336, D338, D339 and D391).

# Page size

The size tests in `ikarita-view` passed. The first test measures the
exact text of the three deliveries of this build. The second uses the
same template script and style that the local server sends.

```sh
cargo test --locked -p ikarita-view the_style_and_the_script_of_each_delivery_are_at_most_180_000_bytes -- --nocapture
cargo test --locked -p ikarita-view the_template_view_is_in_no_delivery_and_has_at_most_24_000_bytes -- --nocapture
```

All values in the table are bytes. 1 KB is 1,000 bytes (12g).

| Code | Measured | Limit | Bytes left |
| --- | ---: | ---: | ---: |
| Page of `open` (local) | 174,054 | 180,000 | 5,946 |
| Page of `open --out` (file) | 161,929 | 180,000 | 18,071 |
| View of the share service (shared) | 170,654 | 180,000 | 9,346 |
| Template view | 17,365 | 24,000 | 6,635 |

The values for `local` and `file` are the sum of the three inline blocks
of code (ground script, style and main script). The value for `shared`
is the sum of `ground.js`, `view.css` and `view.js`, including their
licence comments. The files of the released shared view have the same
sum, 170,654 bytes. The template limit is separate (D391). The code has
its original text and comments.

The audit used `ScratchRepo.withComparedPoint` from
`tests/browser/support/repo.js` to make the same git history as the page
tests. It used the release binary with `open --out <file> --since HEAD~1`
and `open --since HEAD~1` in the scratch repository. The local page was
copied from the path that the second command printed.

| Example-fleet page | Full file | Style and script | Data and HTML |
| --- | ---: | ---: | ---: |
| File | 446,729 | 161,929 | 284,800 |
| Local | 458,954 | 174,054 | 284,900 |

The data and HTML value is the size of the full file less the size of
the three code blocks, as in `tests/browser/specs/size.spec.js`. The
285,000-byte limit (D338) is checked on the file delivery. It has 200
bytes left. The local delivery has 100 more data and HTML bytes. The
limit is a small, fixed guard for this example. The audit must measure
other maps in phase 1e. The size tests now guard the code and the data
and HTML separately, as specified after finding 1 of the
[M3 audit](../2026-12-15-m3-audit.md).

# Browser method

Playwright 1.66.0 ran headless Chromium 160.0.8195.19 at 1440 × 900 px,
on ink, in offline mode. The page motions were on. No other build or
measurement job ran during the browser measurements.

The audit scratch tool `measure-page.cjs` takes the path of any saved
`open --out` map and a name for its result. It can also open a specified
position after `#`. The tool records the times, the memory, the page
size and the counts in JSON. It keeps these results outside the
repository. For each position, the tool does the following:

1. Open the page in a new browser and a new page in each of five runs.
   Before navigation, set a `MutationObserver` on the document. When the
   first `.box` is present in `#map`, record `performance.now()` in the
   first `requestAnimationFrame` after that. Subtract `responseEnd` of
   the navigation. This is the measure in 12g and
   `tests/browser/specs/speed.spec.js`. Each run must have a different
   `performance.timeOrigin`. The measure starts before the page can
   draw, which can be before `DOMContentLoaded`.
2. In each of the five normal runs, use the same click measure as
   `speed.spec.js` for changes of the view, the level and the selected
   part. The clock starts directly before `element.click()` in the
   page and stops in the next animation frame. Check that the state
   changed. Click Change, Impact and Structure, with 250 ms between
   the changes to let the 200 ms motion finish. Use the first two boxes
   for the selection measure. For the level measure, open the first
   `inside` button and go back to home. For zoom, click `+` one time,
   check that the `viewBox` changed, and click Fit before the other
   measures.
3. Repeat the first-picture measure in five new browsers and pages.
   For each, before navigation, use the Chromium DevTools Protocol
   `Emulation.setCPUThrottlingRate` with rate 4 (D339).

Each first-picture median is of five separate loads. A view median is
of 15 clicks (three directions per run). A level or selection median
is of 10 clicks (two per run). A zoom median is of five clicks. The
middle value, or the upper of the two middle values, is the median,
as in the existing speed test. For a map without boxes, no first-picture
time is available by this method.

The start and end positions for the root reproduce the test of 12g.
The second test starts at `#open=dir:crates`. The full snapshot holds 154
parts, 292 relations and 29 levels. The root has seven boxes and five
lines. The folder `crates/` has 24 parts, 140 relations and, with the
boxes of the outside and removed parts, 30 boxes in its first picture.

# Speed results

All times are milliseconds. The first two rows of each table give all
five load times in the order of the runs. The limit applies to the
median. The limit of 300 ms for the first picture in 12g is for the
root of `example-fleet`. The folder measure gives another baseline for
phase 1e.

| Measure | Root: five runs | Median |
| --- | --- | ---: |
| First picture | 72.8, 54.8, 49.3, 40.4, 44.9 | 49.3 |
| First picture, CPU 4 times slower | 184.9, 146.9, 285.9, 157.7, 156.1 | 157.7 |
| Change of view, 15 clicks | | 3.2 |
| Change of level, 10 clicks | | 13.3 |
| Change of selected part, 10 clicks | | 8.8 |
| Zoom (`+`), five clicks | 0.4, 0.7, 0.5, 0.6, 0.5 | 0.5 |

| Measure | Folder `crates/`: five runs | Median |
| --- | --- | ---: |
| First picture | 56.6, 71.5, 53.8, 61.9, 66.6 | 61.9 |
| First picture, CPU 4 times slower | 184.2, 201.5, 181.8, 193.2, 182.9 | 184.2 |
| Change of view, 15 clicks | | 80.2 |
| Change of selected part, 10 clicks | | 11.0 |
| Zoom (`+`), five clicks | 0.4, 0.5, 0.4, 0.5, 0.8 | 0.5 |

The view results by direction are as follows (five clicks in each
position and direction).

| View change | Root median | Folder `crates/` median |
| --- | ---: | ---: |
| Structure to Change | 9.4 | 87.7 |
| Change to Impact | 3.2 | 80.2 |
| Impact to Structure | 3.0 | 12.1 |

The 100 ms limit of 12g applies to the median of a change of the view,
the level or the selected part. All measured medians are under the
limit. One Structure-to-Change click in the folder took 103.6 ms. The
median for that direction was 87.7 ms. This gives 12.3 ms of spare time
at this position. The limit is for the first animation frame. The time
to complete the movement of the whole picture is a different measure.
The zoom time has the same end point as the click tests and has no
specified limit in 12g. The level change was measured from home only.

# Browser memory

The tool sampled memory after the first picture in each of the five
normal runs, before the clicks and with no forced garbage collection.
The browser opened only the map. The medians are in the table.

| Measure | Root | Folder `crates/` |
| --- | ---: | ---: |
| Browser process tree PSS (bytes) | 210,367,488 | 215,899,136 |
| Browser processes in the sum | 6 | 6 |
| V8 used heap (bytes) | 2,690,456 | 3,244,980 |
| V8 total heap (bytes) | 6,103,040 | 6,103,040 |
| V8 embedder used heap (bytes) | 2,621,840 | 5,657,688 |
| V8 backing storage (bytes) | 540,801 | 543,377 |
| DOM nodes | 566 | 1,904 |

The browser process tree value is the sum of the proportional set size
(PSS) from `/proc/<pid>/smaps_rollup` of the browser process and each of
its descendants. It includes their private resident memory and a
proportion of their shared resident memory. The six processes include
the Chromium process and its child processes, including the renderer.
The value includes browser startup memory. It excludes the Node.js
measurement process and the operating system memory outside those
processes. It is a sample of resident memory at one time, with no peak
or blank-page subtraction.

`Runtime.getHeapUsage` gives the V8 heap and backing memory of the page
target. `Memory.getDOMCounters` gives its DOM counts. These separate
measures help identify changes in the size of the page's objects and
its DOM. They must be compared separately from the process tree PSS.
There is no browser memory limit in 12g.

The audit will use this method for the larger saved maps in phase 1e.
The timings are local measurements, with the same time interval and CPU
throttling method as the CI speed test. The CI check itself runs on an
Ubuntu runner. These measurements cover file delivery. The local server
and the share service have separate checks in later items.
