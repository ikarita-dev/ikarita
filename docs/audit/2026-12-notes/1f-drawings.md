---
type: Audit
title: "December 2026 audit, 1f: Check of the F3 repair"
description: "Counts of work before and after line reuse, and checks of the drawings, selection and motion."
tags: [ikarita, audit, performance]
---

# The change

For the cause and the inputs, see F3 in [1e](1e-page.md). The audit
compared `development` at `50d43b17` with the repair at `0601f633`.
The change in `crates/view/files/js/` passes the old lines from
`motionBefore` to `drawLevel` only on a change of view in the same
level. `lineGroup` can then keep an attached group with the same
route, arrow head, end points and title. It clears the marks, signs
and attributes of the old motion. It puts the group in the new order
of the lines. A changed route or a change of level makes a new group.
The page applies the marks, selection and motion of the new view.

## Focused tests

The audit ran `tests/browser/specs/line-reuse.spec.js` against the
original code. Both new tests failed in Chromium, Firefox and
WebKit (six failures). The line groups were all new, even when
their geometry and titles were equal.

After the repair, all six tests passed. The first test uses the
Fleet level `dir:crates` with `crate:fleet-api` selected. Of the
common lines, it checks the identity of the group and its four
permanent children (title, hit path, route and arrow head). It
checks the markup of every line against a new page at the same
address, including order, signs and marks. It checks the selection
in each view. It also checks that a return from a different level
makes new line groups. The second test interrupts the motion to
Change at its first step, then goes to Impact. It checks the 12
moving arrow heads, at least 128 retained groups and the final
markup against a new page in Impact.

The two existing tests in `tests/browser/specs/motion.spec.js`
also passed in all three browsers. They check the end of the
motion in each direction and the jump with reduced motion. The
expectations of the existing tests are unchanged. Thus the
focused run after the repair had 12 passes.

# Counts of work on a change of view

Use the instrumented method of [1e](1e-page.md#check-of-the-work-in-the-browser).
At 1440 × 900 px, with motion on, load the file offline in Chromium
160.0.8195.19. Open Gitea at `#open=go-module:.` and Fleet at
`#open=dir:crates`. With no part selected, do three rounds of
Structure, Change, Impact and Structure. Wait 350 ms after each
click. Use Playwright `addInitScript` to count SVG creation and
path operations. Call each original browser method with the same
arguments. Compare the line groups by their two ends and node
identity, and compare the `d` and `transform` attributes of their
hit paths, routes and arrow heads.

In the table, S, C and I refer to Structure, Change and Impact.
The counts are the same in the three rounds. The arrows in a
count show the values before and after the repair. New groups
include the groups made again for lines already in the picture.
SVG elements include those of boxes and other parts of the drawing.

| Level | Direction | Common | Same geometry | Retained groups | New groups | SVG elements made |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Gitea | S → C | 3,839 | 3,839 | 0 → 3,839 | 3,841 → 2 | 21,359 → 2,164 |
| Gitea | C → I | 3,839 | 3,839 | 0 → 3,839 | 3,839 → 0 | 21,316 → 2,121 |
| Gitea | I → S | 3,839 | 3,839 | 0 → 3,839 | 3,839 → 0 | 21,316 → 2,121 |
| Fleet | S → C | 140 | 128 | 0 → 128 | 142 → 14 | 953 → 313 |
| Fleet | C → I | 140 | 128 | 0 → 128 | 140 → 12 | 910 → 270 |
| Fleet | I → S | 140 | 140 | 0 → 140 | 140 → 0 | 910 → 210 |

In each round of both versions, Gitea and Fleet add two lines
in Change and remove them in Impact. Gitea has 411 boxes in
each view. Fleet has 31 boxes in Change and 30 in the other
views. On each entry to Change there are 11 marked lines and
11 signs in Gitea, and nine of each in Fleet. Both counts go
to zero on entry to Impact and stay at zero in Structure.

The remaining work of the line signs and the motion is in the
next table. The length and point counts are equal before and
after the repair. The last column gives the median of the three
counts of writes to a line's live path (`d` attribute).

| Level | Direction | Length calls | Point calls | Live path writes |
| --- | --- | ---: | ---: | ---: |
| Gitea | S → C | 11 | 11 | 0 → 0 |
| Gitea | C → I | 0 | 0 | 0 → 0 |
| Gitea | I → S | 0 | 0 | 0 → 0 |
| Fleet | S → C | 33 | 993 | 396 → 300 |
| Fleet | C → I | 24 | 984 | 372 → 372 |
| Fleet | I → S | 0 | 0 | 0 → 0 |

Fleet still calculates 41 points on each of the old and new
shapes of its 12 changed routes. The number of writes can vary
with the number of animation frames. It ranged from 372 to 396
before and 300 to 372 after the repair on entry to Change, and
from 348 to 396 before and 372 to 396 after on entry to Impact.
Gitea keeps all 3,839 common groups in each direction. This
saves the creation of 19,195 SVG elements per change of view.
These counts measure work with an observer installed in the
page. They cannot establish the speed of the uninstrumented page.

# Comparisons of the snapshots and drawings

The audit made maps of the same 14 app revisions with the old
and new builds, with the same comparison commits as in 1e.
The map files and the snapshot data were equal (except the
generation time `made`). The amounts of data and HTML were equal.
The file page style and script increased from 161,929 to 162,853
bytes. The full pages, with the generation time removed, differed
only in the delivery code and its content policy hash.

The audit also generated file pages for 124 of the 131 example
fixtures. These have `expected/map.json`. Use the browser test
helper `ScratchRepo` to make each repository. In the five cases
with a `-before` repository, use the comparison `--since HEAD~1`.
Both versions made all 124 pages without an error.

For each level of every such example and the start and dense
levels of the 14 app maps, open a new document in offline
Chromium, with reduced motion and fonts ready. Check the number
of boxes and lines against the snapshot. Save a SHA-256 digest
of the full `#map` SVG markup, `#views` markup and URL hash at
each of the ten steps below.

1. Start in Structure.
2. Open Change, then Impact, then Structure (three pictures).
3. Hover the box of the source of a line (or a box if there are
   no lines).
4. Select the box with Enter.
5. Open Impact, then Change, then Structure (three pictures).
6. Close the selection with Escape.

The checks also require the expected tab and selection during
these actions, with no page errors or additional requests.

| Inputs | Levels | Comparisons of drawings | Differences | Errors |
| --- | ---: | ---: | ---: | ---: |
| 124 examples | 629 | 6,290 | 0 | 0 |
| 14 app maps | 28 | 280 | 0 | 0 |

These are comparisons of the complete markup and address for the
specified states in Chromium with reduced motion. Their scope
is the tested positions and actions.

## Comparisons with motion on

During the counts of work, the audit also made separate SHA-256
digests of the order of the lines, the complete SVG markup and
the tabs. All nine comparisons of Fleet across versions were
equal for all three values. An earlier Gitea run also had nine
of nine equal comparisons. The page of that run and the page of
the final repair have the same bytes apart from `made`.

In the later Gitea run, under load, eight of nine comparisons
of the raw SVG at 350 ms were equal across versions. All nine
orders and tab digests were equal. The one SVG digest that
differed was on entry to Change. The audit did not save its raw
markup, so the cause of that difference is unknown.

In a further check, the audit saved the full Gitea SVG 350 ms
after entry to Change and again when the fade had completed.
At 350 ms, six opacity attributes still had the value `0.001`.
They were on the route, arrow head and sign of the two new
lines in Change. After the motion, the markup was equal to the
original drawing except for six `style` attributes. These six
style attributes were absent instead of empty. In a capture
with the original code, six numeric opacity values were also
present at 350 ms and zero after 1,550 ms. Thus a wait of 350 ms
can include an intermediate step of the motion. This diagnostic shows the
observed cases only. The motion tests above check completion
against a new drawing for Fleet.
