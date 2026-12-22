---
type: Audit
title: "December 2026 audit, 1a: Plan for the checks of the controls"
description: "The assets, trust boundaries, existing checks and known limits of ikarita 0.1.0-alpha.16. Plan for the verification of the documented controls in phase 1."
tags: [ikarita, audit, controls]
---

# Scope

The base is `development` at `50d43b17`, after the release
`0.1.0-alpha.16`. The four questions of the [brief](../../brief.md) are the
measure of the value of ikarita. The controls below protect the data and
the work of the person who uses the map. They also help the tool give
correct results and stay available.

This item records the design and the checks that exist in the
repository. The results of the checks belong to 1b, 1c and 1d. The lead
records the speed, memory and size measurements of 1a separately. The
plan also names the limits that the measurements must keep.

Sources: [overview](../../spec/01a-overview.md), [decisions](../../decisions.md),
[handoff](../../handoff.md), [map of ikarita](../../ikarita/README.md),
[security policy](../../../SECURITY.md) and [audit prompt](../../prompts/external-audit-2026-12.md).

# Assets and trust boundaries

| Asset | Boundary and documented control |
| --- | --- |
| Source files, other files on the computer and the contents of the index and of commits | The reader receives a root and a list of regular files. The core checks the places of its facts. Each reader treats the contents as data. The child process and the command runner have limits. |
| The committed map, the git hooks, the merge driver, the CI job of the repository and agent rules | The tool owns its map files. The setup and the hooks have rules for what they can write and add to the index, and when a commit can be replaced. The other files and edits belong to the person. |
| The map in the browser, and the person's local settings | Text from the repository is data in the page. The page has a content policy. A served page has a local server key. Only the routes and files of that server can give a preview or save a template. |
| The description, paths and other facts in one snapshot | A snapshot has a specified list of fields. It must omit the private system and git data that the design lists. A page file contains plain map data. A shared link gives access to the snapshot. |
| The share key, the delete token and the locked data | The CLI or browser locks the snapshot. The service receives the locked bytes. The browser receives the key in the fragment of the link. The service stores only the hash of the delete token and the prescribed metadata. |
| Service storage, response time and availability | The HTTP routes check requests. There are limits of size and requests, and expiry rules. The service gives versioned files of the view. |
| The distributed tool, crates, views and release files | The build and the published files cross a boundary between the repository and the distribution services. CI checks the dependencies and the build. Release approval, the permissions of the workflows and Trusted Publishing control the distribution. |

The main input that the tool must handle safely is a repository whose
code, manifests, paths or comments the person cannot trust. The reader
and the page must handle this input as data. The boundaries also include
an external command that returns facts to the reader, a git tree that
the tool exports, a request to the local server or share service, and
a dependency that the build uses.

# Assumptions of the design

- The person installs ikarita, controls the tool environment and chooses
  the repository. The normal run uses the system, git and the language
  tools of the person. The runner has specific checks on their calls.
- The CLI runs with the rights of the person. The parse child limits the
  effects of a parse failure and lets the system take back its memory.
  The documented model is a process with limits (03e).
- The reader makes no build, installs no packages, evaluates no app
  code and uses no network (D59, D272, 03g, 19a, 27a). Sending a share
  is a separate action (D84, D192, D349).
- The local page depends on the origin checks of the browser. The served
  page binds to the loopback address. The specification uses a per-server
  key for calls that use data or change settings (D348, D391).
- The complete share link is sufficient to read a share (D83). The person
  who opens it trusts the service that supplies the view (14f). The
  service sees the metadata that 14f lists, and the request at the time it
  arrives. File sharing gives the reader a plain page file (D82).
- The scope of 14f includes the service's own logs. The privacy page gives
  the separate conditions of the hosting provider. The tool of another
  operator can use that operator's share service (D87).
- The build of alpha.16 supports Linux and macOS, with git from 2.31 and
  with the browsers in the spec. The tests that need other systems or
  programs must say which of them were available.

# 1b. The readers, the parse child and the paths

The rules are in [03a](../../spec/03a-reader-boundary.md),
[03e](../../spec/03e-command-runner.md), [03g](../../spec/03g-reader-rules.md),
[04a](../../spec/04a-rust-reader.md), [04b](../../spec/04b-rust-modules.md),
[04c](../../spec/04c-rust-relations.md), [05a](../../spec/05a-go-reader.md),
[06a](../../spec/06a-wrangler-reader.md), [09a](../../spec/09a-committed-map.md),
[19a](../../spec/19a-js-reader.md), [25a](../../spec/25a-component-files.md) and
[27a](../../spec/27a-ruby-reader.md).

Check the following controls with the existing tests.

| Control | Existing tests |
| --- | --- |
| Restrict reads and facts to the file list. Reject paths that leave the root. Skip symbolic links and submodules. Distinguish a file that a limit refuses from a file with a syntax error, and a broken manifest that stops the command. | `tests/commands/repository_edges.rs`, `tests/commands/workspace_edges.rs`, `crates/core/src/files/tests.rs`, `crates/model/src/boundary/tests.rs`, `crates/reader-js/src/paths/tests.rs` |
| Start only the permitted calls of cargo and go, with the runner's rules for arguments, folder, toolchain and environment. Set the command time limit and stop its process group. | `crates/exec/src/arguments/tests.rs`, `crates/exec/src/language/tests/`, `crates/exec/src/call/tests.rs`, `tests/commands/signals.rs`, `tests/commands/streams.rs` |
| Parse in a child for Rust, Go, JavaScript, TypeScript and Ruby. Check the documented file, token and depth limits, the limit of work of one child, the time limit of its request, and the Linux memory limit. Continue with the other files after a file stops its child (D156, D163, D490). | `crates/exec/src/child/tests.rs`, `tests/commands/parse_child.rs`, the `child` and `guard` tests of the readers, `crates/reader-ruby/src/child/batch_tests.rs` |
| Read the supported manifests and configuration as data. Keep the bounds on nesting, lists, references and code files (D228, D401, D470). Keep the component scanner linear. | `crates/jsonc/src/json/tests.rs`, `crates/reader-wrangler/src/toml/tests.rs`, `crates/reader-js/src/child/tests.rs`, `crates/reader-js/src/component/tests.rs`, `crates/reader-ruby/src/yaml/tests.rs` |
| Preserve the owner's files. Use safe output names, treat text in messages as data, and apply the map-folder safety rules also on a disk that ignores letter case (D150, D165). | `tests/commands/safety.rs`, `map_folder_edges.rs`, `other_repository.rs`, `other_repository_case.rs`, `names.rs`, `root_not_utf8.rs` in `tests/commands/`, and `crates/core/src/pages/names/tests.rs` |

Run the checked-in unit tests for `ikarita-exec`, `ikarita-model`,
`ikarita-core`, `ikarita-jsonc` and the five `ikarita-reader-*` crates.
Run the `commands` test binary with `cargo test --locked --test commands`.
Record the result of each control group. For an environment-dependent
check, record if it ran or was skipped.

# 1c. Git, the page and the local server

The rules are in [10a](../../spec/10a-commands.md),
[11a](../../spec/11a-freshness-hooks.md), [11b](../../spec/11b-freshness-setup.md),
[11c](../../spec/11c-freshness-ci.md), [11d](../../spec/11d-freshness-merges.md),
[11e](../../spec/11e-freshness-replace.md), [12a](../../spec/12a-interactive-page.md),
[12e](../../spec/12e-page-card.md), [12g](../../spec/12g-page-grounds-tests.md),
[14a](../../spec/14a-sharing.md) and [23b](../../spec/23b-local-server.md).

| Control | Existing tests |
| --- | --- |
| The git calls use their specified argument and environment rules. The tool works with its selected index or exported tree. Paths remain literal. The map of the commit contains the facts of that commit. | `crates/git/src/paths_tests.rs`, `environment_tests.rs` and `history_tests.rs` in `crates/git/src/`, `tests/commands/git_environment.rs`, `tests/freshness/index.rs`, `tests/history/` |
| Keep the person's hooks and respect the hook manager. Set the merge driver only for hooks that call ikarita. Preserve the content of foreign files. Keep the person's unstaged edits. | `tests/freshness/install.rs`, `kept.rs`, `managers.rs`, `real_managers.rs`, `merge_setting.rs`, `merges.rs`, `index.rs` |
| Apply the replacement rule of D120 and D160. Preserve the message, parents, author, committer and signature key of the commit. On a failure, keep the commit and give the prescribed message. Keep CI job updates and the agent rules within their specified boundaries (D161, D340). | `crates/git/src/replace/tests.rs`, `crates/git/src/replace/signing_tests.rs`, `tests/freshness/signed.rs`, `index.rs`, `job_upgrade.rs`, `agents.rs`, `source_build.rs` |
| Put the data in the HTML with the specified encoding. Draw its text as text nodes. Keep the content policy of the page, its script and style hashes, and the restricted links to code of D146. Keep the snapshot fields within 14a. | `crates/view/src/policy_tests.rs`, `page_tests.rs`, `tests/commands/open_snapshot.rs`, `open_links.rs`, `open_service.rs`, and `tests/browser/specs/shared.spec.js`, `privacy.spec.js` |
| The local server binds to `127.0.0.1` (D348). Check the Host, server key and Origin rules, the refusal of cross-origin preflights, and the request size and time limits. Get file previews only by known stable names. Use the settings checks and write by rename. Only the Share action sends locked data (D349, D350, D391). | `src/serve/tests.rs`, `src/serve/limits_tests.rs`, `tests/commands/served.rs`, `tests/browser/specs/template.spec.js`, `template-components.spec.js`, `send.spec.js` |

Run the `ikarita-git` and `ikarita-view` unit tests and the local server
unit tests of `ikarita`. Run `cargo test --locked --test freshness` and
`cargo test --locked --test history`. Use the `commands` evidence from
1b for the commands that are common to these areas. Run the checked-in
Playwright tests for these areas in Chromium, Firefox and WebKit, with
their local fixtures. Record when a real hook manager or a browser was
unavailable. The tests of git 2.31 give separate evidence when that
version can run.

# 1d. Sharing, the service and the supply chain

The rules are in [14a](../../spec/14a-sharing.md),
[14b](../../spec/14b-share-service.md), [14c](../../spec/14c-share-commands.md),
[14d](../../spec/14d-share-lock.md), [14e](../../spec/14e-shared-page.md),
[14f](../../spec/14f-share-service-safety.md),
[16b](../../spec/16b-tests-release.md) and [16d](../../spec/16d-libraries.md).

| Control | Existing checks |
| --- | --- |
| The lock follows the specified IKS1 format in the CLI and browser. The key is made locally. Keep the limits of 32 MiB of plain text and 2 MiB of locked data. The snapshot and the records contain only their specified fields (D83, D142). | `crates/share/src/lock_tests.rs`, `tests/browser/specs/lock.spec.js`, `tests/commands/open_snapshot.rs`, `src/sharing/record/tests.rs`, `tests/share/share_link.rs`, `unshare.rs` |
| Send only locked bytes after the user's Share action. Use the selected service, the prescribed local record and its file modes. Save the delete token, and put the share key in the fragment of the URL. | `src/sharing/address/tests.rs`, `tests/share/tool.rs`, `share_errors.rs`, `unshare.rs`, `tests/browser/specs/send.spec.js` |
| Keep the specified HTTP API, request limits, expiry, R2 metadata and delete-token checks. Give the specified response headers and CORS on the two write routes only when enabled (D193). Keep released views available. | `share-service/src/api_tests.rs`, `cors_tests.rs`, `pages_tests.rs`, `site_tests.rs`, `tests/share/api.rs`, `cors.rs`, `expiry.rs`, `pages.rs` and the `view` CI job |
| Apply the dependency and release controls (D158, D164, D166). | `deny.toml`, `Cargo.lock`, `cargo deny --workspace check`, `.github/workflows/ci.yml`, `.github/workflows/release.yml`, the published-package build check in `cargo xtask ci` |

Run the unit tests of `ikarita-share` and `ikarita-share-service`. Run
`cargo test --locked --test share` with its local Workers runtime and
local bucket when the prerequisites of 16b are available. Use the local
Playwright tests of the lock, share button and shared page in the three
browsers. These are the existing format, behavior and interoperability
checks of the lock.

For the supply chain, read the documented dependency rules and the
workflow configuration. Compare the CI and release rules to 16b and 16d.
Record the scope of the dependency check and any approved exceptions.
The `cargo deny` check needs its advisory database. Record the source
and date of the data used, or that the check could not run. Verify the
presence of the rules for locked builds, pinned actions, read-only CI
permissions, checkout credentials, release approval, OIDC publication,
checksums and build attestations. The release workflow itself stays
outside the execution checks.

# 1e. Performance and size checks

The baseline and the measurements on public apps are separate from this
plan. The limits below apply to the checks on alpha.16. They follow
[12g](../../spec/12g-page-grounds-tests.md),
[16b](../../spec/16b-tests-release.md) and [23b](../../spec/23b-local-server.md).

| Check | Limit and existing guard |
| --- | --- |
| Map time and expected counts for 1 000 files | 15 s per debug speed test, each in isolation (`tests/speed.rs`, D495, D496) |
| Combined script and style of each page delivery | 180 000 bytes (`crates/view/src/modes_tests.rs`) |
| Script and style of the template view together | 24 000 bytes (D391, view crate tests) |
| Data and HTML of `example-fleet` | 285 000 bytes (`tests/browser/specs/size.spec.js`) |
| The page of `example-fleet` | First picture in less than 300 ms, a change of view, level or selection in less than 100 ms (12g, `tests/browser/specs/speed.spec.js`) |

Run `cargo test --locked --test speed -- --nocapture` with no other test
binary running at the same time. Record the sizes and times with their
existing measurements. Record the build type, operating system, tool
versions, counts, elapsed time and memory for each real-app measurement.
Record the browser and map size for each page measurement. The baseline
must distinguish measurements of this computer from the old CI figures.

# Prior audits and accepted limits

The audits of [M1](../../audit/2026-12-13-m1-audit.md),
[M2](../../audit/2026-12-15-m2-audit.md), the
[M2 verification](../../audit/2026-12-15-m2-verification.md) and
[M3](../../audit/2026-12-15-m3-audit.md) are part of the design record.
They cover many of the same controls. Use them to identify existing
regression tests and accepted behavior.

- M1 covers the readers, the runner, map output safety, names and
  messages. D156 and D163 add the parse child and the path budget.
  D165 settles issues 03 and 04. The very large flat Rust function
  that the guard refuses is an accepted limit. The map tells the person
  when the path budget or a file limit prevented a complete read. The
  child on macOS has no system memory limit (03e, `README.md`). The
  repair of the submodule in another letter case has its own tests.
- M2 covers the installation and behavior of the hooks and the
  replacement of commits. The accepted replacement copies the committer
  (D160), and a replacement with a different signature key must stop.
  The M2 verification records repairs of findings 9, 10, 11, 12, 18,
  19 and 22. The M3 audit records additional repairs. Use these as
  regression checks. The limits of the hook in D73, D120, D121 and
  D122 remain part of the design.
- M3 records the earlier page size and content-policy findings. Compare
  the current checks to the current limits and policy. The old numbers
  in M3 belong to that version. D495 and D496 now specify the speed
  tests. Known page layout items belong to phase 2 (see the handoff).
- A share needs the complete link. The operator of the service supplies
  the view that opens it. A lost delete record leaves expiry to stop the
  share. These are the accepted conditions in 14a, 14c and 14f. The
  separate private link is a later feature (D90). The rate limits of
  14b are approximate and apply by location. The CORS behavior and its
  limits are documented in 14f (D193).
- D164 permits the one documented `chrono` advisory exception through
  `worker`. D166 records the TLS provider and the source of certificate
  roots. Keep the checks and the review of each exception that the
  decisions require.

Record the current test results with references to these earlier
findings. A prior accepted limit, a prior repair or a spec decision is
not a new finding when its documented condition holds.

# Evidence and exclusions

- Run only existing defensive checks and tests of documented behavior.
  Use temporary fixtures and public examples. This phase does not
  search for new vulnerabilities, make attack proofs or analyze the
  cryptographic primitives.
- The service tests use a fake or local service and storage. Live service
  requests, deployment, a real release and a test of publishing
  credentials are outside this plan. No access to private repositories
  is necessary for these checks.
- The boundaries of the operating system, browser, language tools and
  hosting services are assumptions of these checks. This plan does not
  audit those products. Platform-specific controls need a test on that
  platform for a verified result.
- Record the command, what ran, whether it passed, any skip, and the
  reason for a check that could not run. Keep the existing limits,
  tests and checks. A pass is evidence for the behavior that the test
  checks.
- Follow [SECURITY.md](../../../SECURITY.md) for private vulnerability
  reports. Public notes contain the test results and documented rules.
  Keep keys, tokens, complete share links and private data out of all
  public files.

No tests ran as part of the preparation of this plan. No product code
or design rule changed.
