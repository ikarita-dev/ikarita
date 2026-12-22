---
type: Audit
title: "December 2026 audit, 1b — Readers, the parse child and paths"
description: "Results of the existing checks of the reader boundary, the command runner, the parse child, the reader limits and the safety of map files."
tags: [ikarita, audit, readers, controls]
---

# Method and results

The base is `development` at `50d43b17` (`0.1.0-alpha.16`). The checks
follow the [plan](1a-control-plan.md). They ran on Linux x86-64, with
Rust and Cargo 1.100.1 and Go 1.27.5, as a user without root rights.
The tests use temporary repositories and a separate home folder. Both commands ended with exit code 0 on the first run.

```sh
cargo test --locked -p ikarita-exec -p ikarita-model -p ikarita-core \
  -p ikarita-jsonc -p ikarita-reader-rust -p ikarita-reader-js \
  -p ikarita-reader-ruby -p ikarita-reader-go -p ikarita-reader-wrangler
cargo test --locked --test commands -- --nocapture
```

| Test group | Passed | Failed | Ignored |
| --- | ---: | ---: | ---: |
| `ikarita-core` | 273 | 0 | 0 |
| `ikarita-exec` | 72 | 0 | 0 |
| `ikarita-jsonc` | 11 | 0 | 0 |
| `ikarita-model` | 131 | 0 | 0 |
| `ikarita-reader-go` | 79 | 0 | 2 |
| `ikarita-reader-js` | 106 | 0 | 0 |
| `ikarita-reader-ruby` | 86 | 0 | 0 |
| `ikarita-reader-rust` | 189 | 0 | 3 |
| `ikarita-reader-wrangler` | 43 | 0 | 0 |
| Total unit tests | 990 | 0 | 5 |
| `commands` | 164 | 0 | 0 |

Two of the 164 command tests ended early because the disk keeps letter case (see below).
All other command tests ran. The nine doc-test groups had no tests.

# Reader boundary and command runner

[03a](../../spec/03a-reader-boundary.md) and [03g](../../spec/03g-reader-rules.md)
restrict the files to the repository list of regular files, with no symbolic
links or submodules. The reader gives facts only. The core checks their
places against the list. The reader never builds or runs the app.

| Control | Existing tests that passed |
| --- | --- |
| Reads and facts in the tree | `core::check::tests::a_path_that_is_not_in_the_list_of_files`, `exec::regular::tests::a_link_a_folder_a_fifo_and_a_socket_are_not_read`, `reader-js::paths::tests::a_path_from_a_folder_never_leaves_the_repository`, `commands::repository_edges::a_root_file_outside_the_tree_gives_the_entry_and_no_crate` |
| Errors and file list | `commands::repository_edges::a_root_file_that_git_ignores_is_a_target_that_does_not_count`, `a_rust_file_that_a_limit_refuses_is_not_a_file_with_a_syntax_error`, `commands::workspace_edges::a_broken_manifest_with_the_words_of_cargo_is_a_broken_manifest` |
| Argument list and folder | `exec::arguments::tests::cargo_metadata_permits_only_its_list_of_arguments`, `go_list_permits_only_the_mod_mode_readonly`, `each_forbidden_argument_of_go_list`, `exec::language::tests::tree::the_manifest_path_must_be_a_file_of_the_tree`, `a_folder_outside_the_tree_is_internal_and_starts_nothing` |
| Environment and toolchain | `exec::language::tests::cargo_gets_the_environment_of_03e`, `go_gets_the_environment_of_03e`, `toolchain::a_toolchain_file_of_the_repository_has_no_effect_on_the_real_cargo`, `exec::channel::tests::a_symbolic_link_gives_no_channel`, `a_file_larger_than_the_limit_gives_no_channel` |
| End of a command | `exec::language::tests::the_time_limit_is_60_seconds_with_the_message_of_03e`, `exec::call::tests::the_time_limit_kills_each_program_of_the_group`, `commands::signals::a_signal_stops_each_child_of_the_tool`, `commands::streams::the_same_results_with_no_network` |

The runner rules of [03e](../../spec/03e-command-runner.md) give a time
limit of 60 seconds per command. They permit `cargo metadata` (format 1,
no dependencies, offline) and `go list` (also `-m`, `-mod=readonly`,
without build or tool-execution flags). The runner uses absolute entries
of `PATH` only, runs cargo in `/`, and gives controlled environment values
to cargo and go. The toolchain file limit is 64 KiB and a channel name
has at most 100 bytes. A path value gives no channel. The network
namespace test ran. The JavaScript no-program test and the Go and
Wrangler unreadable-file command tests also ran and passed.

# Parse child and reader limits (D156, D163, D490)

[03e](../../spec/03e-command-runner.md) sets 60 seconds per file in a
request, a 60-second start limit, recycling after 1 000 000 tokens of
work, and a Linux address-space limit of 4 GiB (or the lower hard limit
of the system). A child that stops is tried one more time, except at the
time limit. `exec::child::tests::a_child_that_ends_after_its_work_is_started_again`,
`a_child_that_stops_two_times_stops_the_request` and
`a_child_at_its_time_limit_is_killed_and_not_started_again` passed. These
tests check the runner's response to a child and use shorter time limits.

All seven `commands::parse_child` tests passed. They include
`a_rust_file_whose_child_passes_the_memory_limit_is_refused` (Linux),
`a_rust_file_whose_child_stops_is_refused_and_the_map_goes_on`,
`a_go_file_whose_child_stops_is_refused_and_its_package_goes_on`,
`a_javascript_file_whose_child_stops_is_refused_and_the_map_goes_on` and
`a_ruby_file_whose_child_stops_in_a_request_of_many_files_costs_only_itself`.
The map gives `files too large or too deeply nested to read` and the
other files still give their facts.

| Reader | Documented limits | Existing tests that passed |
| --- | --- | --- |
| [Rust 04b](../../spec/04b-rust-modules.md), [04c](../../spec/04c-rust-relations.md) | 8 MiB, 2 000 000 tokens, guard count 20 000, module level 64, 10 000 code facts per file; parse stack 1 GiB | `guard::tests::a_file_with_too_many_tokens_passes_the_limit`, `guard::differential::the_guard_counts_at_least_the_depth_of_the_tree_of_syn`, `walk::deep_tests::deep_files_under_the_limits_finish_on_the_large_stack`, `child::tests::a_file_keeps_at_most_the_budget_of_paths`, `source::tests::a_file_that_is_not_utf8_has_a_syntax_error_and_no_module` |
| [Go 05a](../../spec/05a-go-reader.md) | 8 MiB, 2 000 000 tokens; 1 000 000 tokens of kept trees per package, at most two parses per file, stack 256 MiB | `commands::repository_edges::a_go_file_larger_than_8_mib_does_not_parse`, `a_go_file_with_too_many_tokens_does_not_parse`, `package::tests::the_kept_syntax_trees_of_a_package_stay_within_the_budget` |
| [JS 19a](../../spec/19a-js-reader.md), [25a](../../spec/25a-component-files.md) | 4 MiB, 500 000 tokens, 10 000 imports per file, 20 000 kept code files; configuration 10 000 000 bytes and 1 000 levels, 1 000 patterns and 100 targets per pattern, 16 files per chain | `child::tests::a_file_over_a_limit_or_not_utf8_is_refused_and_a_minified_file_is_not_parsed`, `child::tests::the_limits_hold_for_a_component_file`, `tsconfig::tests::a_chain_of_extends_stops_after_16_files`, `exports::tests::the_limits_of_patterns_and_targets`, `component::tests::the_scan_stays_linear_on_elements_with_no_end` |
| [Ruby 27a](../../spec/27a-ruby-reader.md), D490 | 4 MiB, 500 000 tokens, 10 000 references and requires per file, 20 000 kept code files; `database.yml` 10 000 000 bytes; batches at most 64 files and 250 000 bytes (larger file alone) | `child::tests::a_file_over_a_limit_or_not_utf8_is_refused`, `parse::tests::over_the_limit_the_first_references_count`, `child::batch_tests::a_request_holds_at_most_its_count_of_files_and_its_bytes`, `a_file_that_stops_the_child_in_a_request_costs_only_itself` |
| [Wrangler 06a](../../spec/06a-wrangler-reader.md) | 10 000 000 bytes, valid UTF-8, JSON/JSONC depth 1 000 | `jsonc::json::tests::a_deep_nesting_is_a_parse_error_and_not_a_crash`, `reader-wrangler::toml::tests::a_deep_nesting_is_a_parse_error_and_not_a_crash` |

JS configuration files and unreadable Ruby manifests give entries and
the map goes on (D228, 27a). A broken Wrangler or Cargo manifest stops
the tool. Ruby `yaml::tests::the_forms_that_cannot_be_read` passed for
the schedule rules of D470. These checks use configuration as data.

# Map files and paths (D150, D165)

The checks of [09a](../../spec/09a-committed-map.md) protect foreign files
and refuse links and other repositories at map folders. The page names
escape special bytes, letter case and reserved names. Segments over 100
bytes use the first 80 bytes (shortened to a whole escape), `~~` and 16
hash digits. `core::pages::names::tests::the_encoding_of_a_name`,
`each_reserved_name_is_escaped` and `a_long_segment_never_ends_inside_an_escape`
passed. Both `commands::safety` tests passed. So did `commands::folder::docs_or_the_map_folder_as_a_link_blocks_the_map`,
`commands::other_repository::another_repository_inside_the_map_folder_blocks_the_map`,
the three `commands::names` tests for control characters, and both
`commands::root_not_utf8` tests. The signal test confirmed that map files
remain in the old or the new state.

# Checks with public code and gaps

Two ignored corpus probes ran separately. [Gitea (`07a051fab061`)](https://github.com/go-gitea/gitea/tree/07a051fab061b47ae303f3aee9e3e9e98d8729ea),
`tokens::tests::the_count_refuses_no_real_file`, counted 3 301 readable Go files of at most 8 MiB.
No file exceeded the 2 000 000-token limit (maximum 24 433). [Lemmy (`367901fb922e`)](https://github.com/LemmyNet/lemmy/tree/367901fb922ecde0a38dfafa8b8e3655feed2506),
`guard::probes::the_guard_refuses_no_real_file`, counted 529 readable UTF-8 Rust files that tokenize.
No file exceeded either the 20 000 guard count or 2 000 000-token limit (maximum guard count 63).
The probes check those counts only.

The default run ignored both corpus probes, the long Go and Rust differential tests, and the manual Rust stack probe.
The two long tests and the stack probe stayed out of the checks. The macOS-only decomposed folder name
and path length checks were not compiled. `commands::folder::a_map_file_under_another_letter_case`
and `commands::other_repository_case::a_submodule_in_another_letter_case_blocks_the_map_on_a_disk_that_ignores_it`
returned early. Their checks for a disk that keeps case passed.

The macOS child has no system memory limit (D156). D165 accepts the refusal of a very large flat Rust function.
These are still documented limits. Each test gives evidence for the behavior it checks.
The checks made no new measurement of memory or of each reader limit on all files.
No product code changed and no new finding was established in this item.
