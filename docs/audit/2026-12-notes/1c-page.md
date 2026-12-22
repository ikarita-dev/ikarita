---
type: Audit
title: "December 2026 audit, 1c: Page and local server controls"
description: "Results of the existing checks of the HTML page, its snapshot and the local server of ikarita 0.1.0-alpha.16."
tags: [ikarita, audit, controls]
---

# Scope

The base is `development` at `50d43b17` (0.1.0-alpha.16). The tests
check the controls in the [plan of 1a](1a-control-plan.md), on Linux
x86-64 on 2026-12-23. The rules are in
[12a](../../spec/12a-interactive-page.md),
[12e](../../spec/12e-page-card.md),
[12g](../../spec/12g-page-grounds-tests.md),
[14a](../../spec/14a-sharing.md),
[14e](../../spec/14e-shared-page.md) and
[23b](../../spec/23b-local-server.md).

The map must give the reader the facts and places of the code without
running the code of the repository. A person must be able to see the
architecture and the impact of a change while keeping their local
settings and data under their control.

# Test runs

The audit uses the existing tests with the examples and temporary
repositories that they make. The two other Rust runs in the table
are shared evidence from the lead and 1b.

| Command | Pass | Fail | Ignore |
| --- | ---: | ---: | ---: |
| `cargo test --locked -p ikarita-view -- --nocapture` | 37 | 0 | 0 |
| `cargo test --locked -p ikarita --lib -- --nocapture` | 175 | 0 | 0 |
| `cargo test --locked --test commands -- --nocapture` | 164 | 0 | 0 |

The library runs use the debug test build. The view crate also ran
its doc-test harness, which has no tests. The CLI library run includes
13 tests under `serve::` and seven under `settings::tests`.
Two `commands` tests returned early because the disk keeps letter case.
See [1b](1b-readers.md) for their names and the platform limits.

# The page

The snapshot is compact JSON (14a). The HTML data block encodes each
`<` as `\u003c` (12a). The view uses the DOM to show text and shapes.
The content policy limits the scripts, styles and network requests
as specified for each delivery (12g, 14e, D192, D391). Links to code
have the form in D146 and 12e.

All the following `ikarita-view` tests passed.

| Test name | What it checks |
| --- | --- |
| `tests::no_text_of_the_data_ends_its_block_or_becomes_a_token` | The text of the data stays in its block. |
| `tests::the_script_never_writes_html_and_never_sets_a_style_attribute` | A source text check of the specified HTML, script and style operations, including the template script. |
| `tests::the_page_holds_everything_and_uses_no_network` | The file delivery has no code to make network requests. The local and shared deliveries each have their specified fetch. |
| `policy_tests::the_policy_comes_before_each_script_and_style` | There is one policy element and it is before the code. |
| `policy_tests::the_policy_allows_no_outside_source_and_no_other_inline_code` | The file page has the specified directives and only hash sources for its scripts and style. |
| `policy_tests::each_inline_script_and_style_block_matches_a_hash_of_the_policy` | The policy hashes match the exact code blocks. |
| `policy_tests::the_page_has_no_inline_event_handler` | The page has no inline event handler. |
| `policy_tests::a_page_of_the_mode_local_may_connect_only_to_its_share_service` | The local file page allows one service address. The address is outside the snapshot. The file delivery does not have it. |
| `policy_tests::an_older_committed_map_has_its_meta_and_the_policy_does_not_change` | The older-map version is a checked value outside the snapshot. The file policy stays the same (D497). |
| `page_tests::a_link_to_the_code_has_the_one_form_of_12e` | The source has the checks of the GitHub base address, the path encoding and the test of `notCommitted`. |
| `service::tests::the_view_of_the_service_has_no_inline_script_and_no_inline_style` | The shared view gets its code from files. |
| `template::tests::only_the_served_page_loads_the_template_view` | The served page loads both template assets from its server. The policy has the specified sources. |
| `template::tests::the_template_view_is_in_no_delivery_and_has_at_most_24_000_bytes` | The other deliveries omit the separate template assets. The assets meet the size limit. |

The commands tests of `open_snapshot`, `open_links` and `open_service`
passed (11 tests). The control checks are as follows.

- `open_snapshot::the_snapshot_follows_14a` and
  `open_snapshot::the_snapshot_holds_no_key_that_the_page_never_reads`
  check the snapshot encoding, fields, map data and places.
- `open_links::the_links_have_the_two_checked_names_and_the_commit`,
  `open_links::an_address_with_a_user_or_another_host_gives_no_link_and_is_never_copied`,
  `open_links::a_changed_file_of_the_map_is_not_committed_and_has_no_link`,
  `open_links::a_changed_file_that_only_a_relation_or_an_entry_point_names_is_not_committed`
  and `open_links::an_untracked_file_that_the_map_does_not_name_is_nowhere_in_the_page`
  check the bases of code links and which paths the map can name.
- `open_service::the_local_page_allows_only_its_share_service`,
  `open_service::a_bad_address_stops_open_before_the_repository` and
  `open_service::the_page_of_out_has_no_share_service` check the service
  address, its use in the page, and its absence from the file delivery.

The CLI library test
`commands::open::page_file::tests::the_page_is_private_and_old_pages_go`
also passed. The test checks modes `0600` for the cached page and `0700`
for its folder, and the removal of old pages with other files kept.

Finding 6 of the [M3 audit](../2026-12-15-m3-audit.md) recorded the
absence of a content policy. The present view tests check the policy and
its hashes. Finding 1 recorded the absence of a guard for the page
size. `modes_tests::the_style_and_the_script_of_each_delivery_are_at_most_180_000_bytes`
implements the guard of D336 in the view crate. The browser tests in
`size.spec.js` implement D338 for the data and HTML of `example-fleet`
and D336 for the local and file deliveries. The separate template view
test implements D391. For the values in this run, see
[the page baseline](1a-page.md). The view tests reproduce the code size
measurements in that note.

# The local server

The server is a local interface of `open` and `template` (D347, D348).
The following tests are in the CLI library. Each passed.

| Test name (under `serve::`) | What it checks |
| --- | --- |
| `limits_tests::the_port_steps_when_the_first_is_busy` | On loopback, the bind function moves to the next port and then to a port of the system. Two generated keys differ. The key text has 64 characters. |
| `tests::the_host_must_be_the_address_of_the_server` | The exact host and port give 200. A different, missing or repeated Host gives 421. |
| `tests::each_call_but_the_page_needs_the_key` | The preview, Save and Share require the correct key. The page and template assets have no key requirement (D391). The template script still checks the Host. An unknown route gives 404. |
| `tests::a_post_from_another_origin_is_refused` | Save accepts the same Origin. Other tested origins give 403. |
| `tests::options_gives_405_with_no_header_of_cors` | OPTIONS gives 405, with no CORS header. The answer includes `nosniff`, `no-referrer` and `Connection: close`. |
| `limits_tests::the_limits_of_a_request` | An allowed Save body can be read. Requests with too large a head or body, or with the specified invalid HTTP forms, are refused. |
| `tests::a_slow_request_is_closed_and_a_real_one_is_answered` | A complete request gets the page. An incomplete request closes in under 15 seconds (the specified limit is 10 seconds). |
| `tests::the_top_of_a_file_comes_only_for_a_part_of_the_snapshot` | The server returns the text, path and import line of a known part. A line is cut at 200 characters. Unknown or invalid names give 404. A file that is not text gives no lines. |
| `top::tests::the_place_of_the_description_of_a_component_file`, `top::tests::the_place_of_the_description_of_a_ruby_file` | The preview has the place of the description according to the language rules. |
| `tests::the_template_is_written_by_rename_with_the_rules_of_the_command` | Save accepts valid settings, refuses invalid settings with 400, leaves no temporary file and updates the template data of the page. |
| `tests::share_goes_through_the_server` | The route forwards the specified Share body and headers and the delete request to the test service. |
| `tests::the_state_is_serving_before_the_lines` | The server is already in the serving state when the tool prints the lines that tell the person how to stop it. |

The seven `settings::tests` passed. In particular,
`the_write_keeps_each_other_line`,
`the_write_renames_a_temporary_file_over_the_old_file`,
`the_custom_rules_name_the_first_rule_that_fails`,
`a_bad_value_is_settings_bad_with_its_line` and
`an_unknown_key_is_a_note_and_stays` check the Save operation and its
validation.

The four `commands::served` tests passed.

- `open_in_a_terminal_serves_the_page_and_saves_the_template` makes
  a local TCP connection, gets the served page with its policy, and
  uses its key to save a template. The process stops on SIGTERM with
  exit 0.
- `template_in_a_terminal_opens_the_template_view` checks the start
  position of `template` and the stop with exit 0.
- `open_with_json_or_no_terminal_writes_one_file` checks the non-served
  command with `--json`.
- `the_served_page_of_an_older_map_names_its_version_and_the_note_is_printed`
  checks the version note, the page meta element and the stop.

The commands tests use the test terminal flag. `CI` prevents the tool
from starting a real browser during these tests.

# Browser tests

The common Playwright run makes its pages with the release build. It
uses the local service and storage from `tests/browser/support/`, and
the configuration has zero retries. Tests of the page file run one
time in the `page-file` project. Other page tests run in Chromium,
Firefox and WebKit. The command is `npx playwright test --workers=2`
in `tests/browser/`. It completed in 7.9 minutes with these results.

| Project | Pass | Fail | Skip |
| --- | ---: | ---: | ---: |
| page-file | 19 | 0 | 0 |
| Chromium | 202 | 0 | 0 |
| Firefox | 198 | 0 | 4 |
| WebKit | 198 | 0 | 4 |
| Total | 617 | 0 | 8 |

The eight skips are specified in the test suite. In Firefox and WebKit
the three tests in `speed.spec.js` and `the real clipboard of Chromium
gets the link` in `send.spec.js` skip. The speed tests and this
clipboard test run in Chromium. The other clipboard tests use a
stand-in and run in all three browsers.

These are the pass counts of the test files of this item (included in
the totals above).

| File | Page-file | Chromium | Firefox | WebKit |
| --- | ---: | ---: | ---: | ---: |
| `privacy.spec.js` | 7 | | | |
| `size.spec.js` | 3 | | | |
| `card.spec.js` | | 12 | 12 | 12 |
| `automatic.spec.js` | | 8 | 8 | 8 |
| `shared.spec.js` | | 26 | 26 | 26 |
| `site.spec.js` | | 31 | 31 | 31 |
| `send.spec.js` | | 6 | 5 | 5 |
| `template.spec.js` | | 15 | 15 | 15 |
| `template-components.spec.js` | | 3 | 3 | 3 |

The checks of the page in a browser are as follows.

- `privacy.spec.js` checks the seven tests of the page file. They
  include `with a remote of GitHub, only the form of codeLinks names it
  (14a, 1)`, `notCommitted holds only the changed file that the map names
  (14a, 7; 12e, step 5)` and `the snapshot inside the page has its
  encoding and its keys (14a, 4)`. The other four tests check the pages
  `shop`, `fleet`, `shopGithub` and `shopUntracked` for the absence of
  system and git data of the test.
- `card.spec.js` checks `a place in the code is a link with a remote of
  GitHub that has the commit`, `a place in the code is text with another
  remote` and `the page opens from a file with no network and a
  localStorage that throws`.
- `automatic.spec.js` checks the combinations of the views and levels
  of `example-shop` and `example-fleet`, on both grounds, at two window
  sizes. It records unexpected network requests, console messages and
  violations of the content policy.
- `shared.spec.js` checks `the HTML of a snapshot is drawn as text`,
  `the view has the headers of 14e and no violation`, and the same
  headers check for the pages `not-found`, `stopped` and `service-error`.
  The tests of earlier views, messages and Share position use the
  same local service. The test `a share of a page of an older committed
  map has no line about it and no mark (D497)` checks the treatment
  of the version note in a shared map.
- `site.spec.js` includes `no other site can frame a shared map, and
  the home page frames only the live map` (14e).
- `send.spec.js` checks `Share sends only the locked map, after the
  click, copies the link, and Delete link deletes it` and `the page of
  open --out and its button Share position send nothing`. It also
  checks the clipboard and the messages when a request or copy fails.
- `template.spec.js` checks `template opens the view on the proposed
  part, with the top of its real file`, `each pick changes the preview,
  and Custom names the first rule that its text breaks`, `Save writes
  the settings file; then nothing is orange, the bar has the chip, and
  a reload keeps it`, `when the server stopped, Save says so and the
  preview keeps the added lines`, and `a page with no server has no
  view and no button: the words before and after a template`.
- `template.spec.js`, `Share of a served page goes through its server
  to the share service (D349)`, checks that the browser sends the
  Share request to the local server. It records no direct browser
  request to the share service.
- `template-components.spec.js` checks `the comment goes inside the
  first script block, below its start tag`, `below a long template,
  the list starts at the start tag of the script` and `a file with no
  script block gets an HTML comment, an Astro file the --- lines`.

# Limits of the checks

- The tests use the documented examples and their fixtures. The tests
  of the view check specific source text and rendered states. They
  give evidence for these checks on the current code.
- The loopback tests connect to loopback, and the route tests check
  the Host, key and Origin. The Origin test above covers Save. The
  key test and the port test give evidence for the key format and
  its use. The tests do not measure the quality of its randomness.
- The request tests exercise the head, Save body and Share body
  limits (8 KiB, 4 KiB and 2 MiB in 23b) and the slow read case. They
  check representative values and do not measure all boundary values.
- The stop of the process with SIGTERM was tested. The command tests
  use a test terminal, and this item did not test the other stop
  signals or the close of a real terminal. The browser tests exercise
  Save after the local server stops. They do not exercise the reload
  message when a different server starts on the same port.
- macOS and a manual run in Safari are outside this run. The browser
  policies depend on the implementation of the browser, including
  Trusted Types where the browser supports them. The CLI uses the
  rights of the person who runs it.
- The service tests use local services. This item did not test the
  live service, code of a private project or the cryptographic
  primitives. The service and the existing tests of the lock belong
  to 1d. The page speed and the measurements of larger maps belong
  to 1a and 1e.

No product code or test changed. This item makes no new test or proof
of a vulnerability.
