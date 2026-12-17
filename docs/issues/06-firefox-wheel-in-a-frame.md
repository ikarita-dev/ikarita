---
type: Issue
title: "In CI, tests of the framed map fail in Firefox on Linux"
description: "The page zoom that Ctrl and the wheel change in one browser test passed to the next test. The fault was in the tests, not in the map. Corrected: each test has a host name of its own. Closed on 2026-12-17: the CI passes on Linux."
x-ikarita-issue-status: closed
x-ikarita-milestone: "0.1.0-alpha.3"
tags: [ikarita, issue, page, tests, firefox]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-17T09:00:10+09:00" }
---

**Closed on 2026-12-17.** The CI on Linux passes with the correction. It
is kept here so that nobody opens it again.

## What we saw

In the CI on Linux, in Firefox only, the test "a click in the map makes it
active: the wheel moves the picture" (`tests/browser/specs/frame.spec.js`)
failed in three of three runs: after the click, the wheel did not change
the `viewBox`. A skip of that test moved the failure: in the next run, the
test after it failed, because a click did not make the map active.
Chromium, WebKit, and Firefox on macOS passed.

## The cause

The test before them sends Ctrl and the wheel to the page. In Firefox on
Linux this makes the page zoom smaller (90 %); on macOS it only scrolls.
Firefox keeps the zoom by host name, for all the contexts of one browser,
and all these tests used one name. So the next test started at 90 %, and
its points were in other places: under the frame, not on the map.

The evidence, on macOS with the setting of Linux
(`mousewheel.with_control.action` = 3):

- The first test failed in 5 of 5 runs of the file, with the same
  `viewBox` as in the CI. With the skip, the test after it failed, as in
  the CI.
- A page with the same host name starts at the smaller zoom. A page with
  another host name does not. The port makes no difference, and a file has
  its own zoom.

## The correction

- Each page of a test with a frame has a host name of its own
  (`tests/browser/support/frame.js`), so no test takes the zoom of
  another one. The skip is removed.
- In the test that sends Ctrl and the wheel, the pointer was under the
  frame after the first wheel, so the second one never reached the map.
  The pointer is now in the middle of the frame, and the test reads the
  `viewBox` at the moment of each event, before the page can zoom.

After it, the file passed 60 times of 60 with the same setting.

## A reader at another page zoom

Checked on 2026-12-16 in Firefox on macOS with the setting of Linux: at
90 %, 100 % and 110 %, a click makes a framed map active, and the wheel
moves the picture and not the page around it. The map has no fault.

## Why it is closed

The job `browser` of the CI runs on `ubuntu-24.04`. It passed in each run
on `development` after the correction, and the eight tests of
`frame.spec.js` passed in Firefox each time:

- run 49802067173 (the merge of the correction, `0b4614b`): 298 passed,
  4 skipped;
- run 49841567750 (`b74b7f0`): 301 passed, 4 skipped;
- run 49933264247 (`4d7e9ba`): 316 passed, 4 skipped.

The 4 skipped tests are the two tests of speed in Firefox and WebKit,
which run only in Chromium.

## Related

- [The page: tests](/spec/12g-page-grounds-tests.md)
- [The tests and the release](/spec/16b-tests-release.md)
