---
type: Audit
title: "December 2026 audit, 1f: Trials of the test repairs"
description: "Regression tests and trials of F1 and F2 on the fixed set of real app maps."
tags: [ikarita, audit, tests]
---

# F1. Two independent limits on the fleet page

The low-severity finding in [1e](1e-size.md) is a defect of the Rust
command test. The repair changes only `tests/commands/fleet.rs`.

- `27f934d0` adds a test for the old size check. All seven samples
  pass the old check. Four of them must fail (one extra byte of code,
  one extra byte of data, two code blocks or four code blocks).
- `6daef553` repairs the check. It counts the contents of the three
  inline style and script blocks in bytes, excludes the JSON block,
  and subtracts the code bytes from the full file size. It checks the
  two limits of 180,000 and 285,000 bytes. The test has UTF-8 characters
  of two bytes to check the byte count.

The new regression test fails at `27f934d0`. All three tests of the
fleet module pass at `6daef553`, including the generated fleet page
with change data and the existing map speed test.

To reproduce, run the first command from the repository root at
`27f934d0` and at `6daef553`. Run the second at `6daef553`.

```sh
cargo test --locked -p ikarita --test commands the_page_size_check_has_two_limits_and_counts_three_code_blocks
cargo test --locked -p ikarita --test commands commands::fleet
```

## Trial on generated pages

The audit made the 14 maps and pages of [1e-inputs](1e-inputs.md) again
with the repaired branch. It compiled the exact Rust function
`page_sizes` from the test in a small temporary program. Its two counts
agreed with the separate HTML scanner on all 14 pages plus
`example-fleet`.

| Measure | Fleet page | All 14 real pages |
| --- | ---: | --- |
| Inline style and script (bytes) | 161,929 | 161,929 each |
| Data and HTML (bytes) | 284,800 | Same as the original inputs |
| Number of code blocks | 3 | 3 each |

The 285,000-byte data and HTML limit applies only to `example-fleet`.
The real pages can contain much more data. Their code is within the
180,000-byte limit. The existing checks of each page delivery and of
the template view also remain in the repository.

# F2. Start of the browser test service

The low-severity finding in [1e](1e-browser-start.md) is a defect of
`tests/browser/support/service.js`.

- `049f5c95` adds a regression test with a local stand-in for wrangler.
  The old port selection fails the argument checks for the first HTTP
  port and both inspector ports. The test also finds one log file in
  place of two.
- `32d61c81` passes port `0` for both inspector sockets and for the
  first HTTP socket. It reads the complete ready line of wrangler,
  checks the port and waits for `/site/site.css` to give status `200`.
  The second start uses the first HTTP port, the same storage and a
  time offset of 172,800 seconds. Each start has its own log.

The five tests of `service-start.spec.js` pass after the repair.
The local stand-in checks both sets of arguments, color codes in the
ready line, an initial `503` before the `200` response to the style
request, the origin, the state folder and both logs. Four more tests
cover a child process exit, a socket in use, a different port on the
second start and a spawn error. The tests of child process failures
check that the process has stopped. The setup retains the 90-second
start limit and has no start retries.

With the release build and the browser test dependencies of [16b](../../spec/16b-tests-release.md),
run this command in each commit. The normal Playwright setup also
starts the real service. The stand-in test itself needs no browser.

```sh
cd tests/browser
npx playwright test specs/service-start.spec.js --project=page-file
```

## Trial with the real local service

The audit also made the 14 maps again at `32d61c81`. The trial used
`plainOfPage`, `lockPlain`, `startWithShares` and `stop` from the
browser test helpers, with the built Worker and the assets from
`xtask view`. It ran `wrangler dev` inside an isolated OS network
namespace with only a loopback interface. The state and temporary
files were in disposable memory. No public service was used.

For each of the 11 public and three private apps, the trial stored a
30-day share and a one-day share at time offset zero. Both starts of
the real service used the same origin and gave HTTP `200` for the style
request. The two ready logs were present. After the second start, the
trial opened the 30-day shares at desktop width in Chromium, Firefox
and WebKit. All 42 loads gave the original box and line counts, with
no extra origin requests or script errors. All 14 one-day links gave
HTTP `410` after the two-day clock offset.

The HTTP port must stay the same so that links from the first start
still open. There is still a time interval when another process could
take this port between the two starts. The repair removes the separate
first HTTP port selection and both inspector port selections. The old
CI log names the socket `direct:1:default`. The [project log](../../log.md)
identifies it as the inspector proxy. The logs do not establish which
other process held the port.

# Comparison of product output

The release builds of the two repaired branches and the original build
at `50d43b17` all have the SHA-256 digest
`18b9bd1b653eca69b6f3eff72846012c138a9c9257125a983035f4411e9478ea`.
Both repairs are changes to tests. The CLI is the same binary.

For both repairs, `ikarita map` and `ikarita open --out` ended with
status zero on all 14 apps. The resulting committed map file trees,
compared commits and sizes matched the original outputs.
All 14 snapshots and all 14 full HTML pages matched when the
comparison omitted only the generation time.
For F1 the audit also compared the rendered SVG and view state in
Chromium at the home level and one dense level of each app. The
comparison included view changes, hover, selection and close. All 280
pictures at the 28 levels matched, with no errors.

The trials cover the defects of the two test areas and check the
product output on the saved input set. The real service trial measures
startup, shared-page box and line counts and the expiry of the shares.
It uses the current view and the prepared snapshots.
