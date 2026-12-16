---
type: Issue
title: "In CI, the wheel does not move a framed map after a click in Firefox on Linux"
description: "One browser test fails in Firefox on Linux and is skipped there. A probe on macOS gives the same failure from a page zoom that the test before leaves behind, so the fault is probably in the tests and not in the map. Open for 0.1.0-alpha.4."
x-ikarita-issue-status: open
x-ikarita-milestone: "0.1.0-alpha.4"
tags: [ikarita, issue, page, tests, firefox]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-16T20:51:00+09:00" }
---

The owner accepted this on 2026-12-16 for `0.1.0-alpha.3`.

## What we saw

The test "a click in the map makes it active: the wheel moves the picture"
(`tests/browser/specs/frame.spec.js`) failed in Firefox in two of two runs
of the CI on Linux. The click made the map active and selected the box.
Then the wheel did not change the `viewBox` in 5 seconds. The same test
passes in Chromium and WebKit, and in Firefox on macOS (200 of 200 runs
under load).

The test is skipped in Firefox on Linux only.

## The probable cause

The test before it sends Ctrl and the wheel to the page. In Firefox on
Linux this changes the page zoom, and Firefox keeps the zoom for the site,
also for the next test. On macOS it only scrolls.

With the setting of Linux (`mousewheel.with_control.action` = 3), Firefox
on macOS starts the next page at the smaller zoom, and the test fails with
the same `viewBox` as in the CI. The point of the wheel is then probably
under the frame, so the page around the map gets the wheel.

This is not confirmed on Linux. We also did not yet check a map in a frame
at another zoom as a reader uses it.

## The open checks

1. A run on Linux, in Firefox, with a site name of its own for each test,
   so that the zoom cannot go to the next test. When it passes there,
   remove the skip.
2. A framed map in Firefox at another page zoom, as a reader uses it: a
   click in the map, then the wheel over the map, must move the picture.
   Record which window gets the wheel. If this fails, the map has a fault:
   correct it, and name it in the known limits of the README until then.

## Related

- [The page: tests](/spec/12g-page-grounds-tests.md)
- [The tests and the release](/spec/16b-tests-release.md)
