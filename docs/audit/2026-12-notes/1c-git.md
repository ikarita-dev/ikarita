---
type: Audit
title: "December 2026 audit, 1c — Git controls"
description: "Results of the existing checks of the git commands, hooks, merge driver and history."
tags: [ikarita, audit, git, controls]
---

# Method and results

The base is `development` at `50d43b17` (`0.1.0-alpha.16`). The checks
follow the [plan](1a-control-plan.md). They ran on Linux x86-64 with
git 2.56.1, Rust and Cargo 1.100.1, as a user without root rights.
The tests use temporary repositories and a separate home folder.
Both commands ended with exit code 0 on their first run.

```sh
cargo test --locked -p ikarita-git -- --nocapture
cargo test --locked --test freshness --test history -- --nocapture
```

| Test group | Reported passed | Failed | Ignored | Ended early |
| --- | ---: | ---: | ---: | ---: |
| `ikarita-git` | 52 | 0 | 0 | 0 |
| `freshness` | 156 | 0 | 0 | 1 |
| `history` | 41 | 0 | 0 | 0 |
| Total | 249 | 0 | 0 | 1 |

The doc-test group of `ikarita-git` had no tests. The initial runs
completed 248 test bodies. The lead also ran the one test that ended
early (see below), and it passed. The tests in the `commands` group in
[1b](1b-readers.md) give additional evidence.

# Git commands and the map of a commit

[10a](../../spec/10a-commands.md) specifies the git environment, the
root of the worktree, the minimum git version (2.31) and the time limit
of 60 seconds per call. [11a](../../spec/11a-freshness-hooks.md) uses the
index of the commit for `pre-commit` and the tree of `HEAD` for the
replacement of a commit (D66). [13a](../../spec/13a-compared-point.md)
specifies the export, with a temporary index for a commit, regular files
only, and filters turned off (D59).

| Control | Existing tests that passed |
| --- | --- |
| Relative git paths and alternate index | All six `ikarita-git::environment_tests`, `paths_tests::a_relative_git_dir_is_read_from_the_current_folder`, `commands::git_environment::a_relative_index_of_a_hook_is_read_from_the_top_of_the_working_folder`, `commands::process::a_git_index_file_given_to_the_tool_is_used` |
| Root path, literal paths and git output | `paths_tests::a_root_whose_name_holds_a_line_end_is_read_whole`, `history_tests::hostile::each_history_call_reads_only_the_hostile_file`, `history_tests::config::the_setting_of_the_person_changes_no_result`, `history_tests::hostile::the_status_gives_a_name_that_is_not_utf8_as_its_bytes` |
| Missing or older git, command failure and time limit | `ikarita-git::tests::a_failed_call_gives_its_first_line_and_a_slow_call_its_limit`, `commands::messages::git_missing_and_too_old`, `commands::messages::git_failed` |
| Export and cleanup | `freshness_tests::exports_an_index_with_no_read_tree`, `exports_the_regular_files_of_a_commit_and_deletes_the_folder`, `turns_off_each_filter_of_the_configuration`, `history::old_map::the_export_keeps_the_pointer_file_of_git_lfs`, `the_cleanup_deletes_only_old_folders_of_the_tool` |
| Correct tree and index | `freshness::events::a_partial_commit_gets_the_map_of_its_content`, `commit_of_paths_repairs_the_real_index`, `commit_in_a_sub_folder_and_in_a_second_worktree`, `history::old_map::the_map_of_a_commit_is_the_map_of_its_tree` |

The checks of the root path and the git paths include the repair of M1,
finding 4. The test of the git call limit uses a shorter limit.
The tests of `git status`, `diff` and the other history calls check that
the path of a file is used as literal text, and the map folder is excluded
from the status of changes (13a).

# Hooks, installation and merges

[11b](../../spec/11b-freshness-setup.md) preserves the hooks of the
person, respects `core.hooksPath` and adds the merge setting only when
the four events call ikarita (D70, D121, D188, D189).
[11d](../../spec/11d-freshness-merges.md) specifies the merge driver
and the repair of conflicts (D72, D122).

| Control | Existing tests that passed |
| --- | --- |
| Hook installation and order | `freshness::install::the_first_map_installs_four_scripts_and_the_merge_setting`, `a_hooks_path_relative_absolute_or_global_gets_no_write`, `the_map_is_of_the_files_that_a_kept_formatter_changed`, `a_kept_hook_that_fails_stops_the_commit_with_its_code`, `a_write_that_fails_is_a_warning_and_the_command_goes_on` |
| Kept hooks and installation bounds | `freshness::managers::an_install_waits_for_the_lock_and_never_moves_a_hook_under_it`, `two_binaries_do_not_write_the_hooks_again`, `freshness::check_limits::a_fifo_as_a_hook_or_a_file_of_a_manager_makes_no_wait`, `freshness::kept::a_commit_that_a_kept_hook_makes_in_another_repository_gets_its_map`, `a_kept_post_commit_hook_sees_the_replaced_commit`, `a_kept_post_merge_hook_pushes_the_replaced_merge` (local repository) |
| Hook managers | `freshness::managers::the_script_of_a_known_manager_is_never_moved`, `a_second_install_of_the_pre_commit_framework_no_longer_stops_each_commit`, both `freshness::real_managers` tests, `freshness::shared::the_shared_hooks_do_nothing_with_no_map_and_outside_git` |
| Merge setting and driver | `freshness::merge_setting::no_merge_setting_when_no_hook_script_was_written`, `the_merge_setting_goes_when_the_hooks_no_longer_call_the_tool`, `a_foreign_file_in_the_map_folder_keeps_both_changes`, `a_foreign_file_with_two_changes_of_one_line_conflicts`, `freshness::old_tool::with_only_an_older_tool_the_driver_does_the_normal_merge`, `a_conflict_of_the_tool_is_not_merged_again` |
| Conflict repair and event rules | `freshness::merges::one_deleted_a_part_and_the_other_changed_it`, `an_unmerged_foreign_file_stays_unmerged`, `map_with_no_conflict_does_not_change_the_index`, `freshness::review::a_stale_record_never_replaces_a_fast_forward`, `freshness::events::no_verify_gives_an_old_map_and_the_next_commit_repairs_it` |

Both real hook managers ran (pre-commit 4.7.0 and lefthook 2.3.3).
Their tests add the lines from `ikarita hooks` and then run commits and
a merge. The tests with a read-only hook folder also ran. These tests
give regression evidence for M2 findings 2, 3, 4, 5, 13–20 and for the
older-tool merge case in M3. The fixed warning that names the missing
tool one time is checked by `freshness::old_tool` and
`freshness::check_limits`.

# Replacement of a commit, CI and agent rules

[11e](../../spec/11e-freshness-replace.md) specifies that a replaced
commit keeps the parents, message, author, committer and signature key
(D120, D160). A failure leaves the original commit. Tests in
`ikarita-git::replace::tests` and `replace::signing_tests` check the
identities, the reflog message and the refusal of a signature that the
tool cannot read. The tests of a signature use fake OpenPGP output and
SSH keys in temporary folders. The SSH tests ran, including
`a_commit_signed_with_another_ssh_key_is_not_replaced` and
`freshness::signed::a_signed_merge_with_log_show_signature_keeps_its_author_and_key`.
`freshness::review::the_merge_of_a_signed_tag_is_not_replaced` and
`freshness::hook_command::commit_not_replaced_with_an_encoding_header`
also passed. They give evidence for the refusal rules of 11e and the
repairs of M2 findings 1, 7, 8 and 11.

[11c](../../spec/11c-freshness-ci.md) gives the version rules and the
boundaries of changes to the index (D68, D161, D340). All tests in
`freshness::index`, `job_upgrade`, `agents`, `setup`, `source_build`
and `template_state` passed. In particular,
`a_failure_after_the_replacement_says_so_and_names_the_repair`,
`a_raise_in_a_commit_of_paths_keeps_the_edit_and_repairs_the_real_index`
and `the_hook_never_stages_an_edit_of_the_person` cover the repair and
the preservation of edits. They give evidence for M2 findings 6, 9 and
10. `freshness::hook_command::the_hook_adds_only_files_of_ikarita` and
`a_file_name_cannot_forge_a_line_of_ikarita_after_a_commit` passed
(M2 finding 22).

# History and gaps

[13a](../../spec/13a-compared-point.md) and
[13b](../../spec/13b-description-age.md) specify the compared point,
the recorded looks, the caches and the age of a description. All 41
history tests passed. These include:

- `point_many::with_200_looks_the_newest_ancestor_and_a_fixed_number_of_git_calls`
  (the repair of M3 finding 5), `point::after_a_rebase_the_newest_look_that_is_an_ancestor`
  and `point::since_that_is_not_a_commit_stops_with_since_not_commit`.
- `looks::two_records_at_the_same_time_lose_no_look`,
  `looks::a_lock_that_stays_taken_fails_after_two_seconds` and
  `old_map_cache::an_invalid_cache_file_is_ignored_and_made_again`.
- `old_map_cache::at_most_50_maps_and_the_oldest_go`,
  `ages_cache::at_most_five_files_of_ages`,
  `ages::in_a_shallow_clone_on_or_before_the_oldest_commit`,
  `ages_uncommitted::a_rename_keeps_the_age_of_the_old_path` and
  `ages::a_git_call_that_does_not_stop_in_its_limit_gives_an_unknown_age`.

`freshness::hook_command::hook_failed_the_commit_passes_with_one_line`
ended early with a note. Git and cargo are in one folder of the PATH
in this environment. The fixture cannot remove cargo from the PATH and
still run git. The lead ran this test separately with a controlled PATH.
A first test environment used a git wrapper that needed `bash`. A second
test environment lacked `dirname`. The working environment put the
system `git`, `sh` and `dirname` in a separate PATH folder from cargo.
The test passed (1 passed, 0 failed, 155 filtered out) and checked the
missing-cargo warning, the commit and the JSON response. No test or
product code changed.

The guard of CI covers rebases, sequences of picks and commits made
with `--no-verify` (D68, D107, D120). Only one pick or revert gets a
replacement. A modify/delete conflict still needs `ikarita map` and
`git commit` (D122). `freshness::picks::several_cherry_picks_and_a_rebase_are_left_to_the_guard`
passed. These checks ran on Linux. The macOS checks, the actual GitHub CI job,
live services and the cryptographic primitives were outside this item.
No product code changed and no new finding was established.

# Git 2.31.8 compatibility

The lead built git 2.31.8 on Linux from the source archive specified
in `.github/workflows/ci.yml`. Its SHA-256 matched the value in CI
(`d2443e368b1394858a1040bd74dacfba46bce2cf3410ef3bc5089a703fc91e9a`).
The local compiler needed `-std=gnu17` to build this version of git.
With that git first on the PATH, the lead ran:

```sh
cargo test --locked --test commands -- --nocapture
cargo test --locked --test freshness -- --nocapture
cargo test --locked --test history -- --nocapture
cargo test --locked -p ikarita-git -- --nocapture
```

| Test group | Reported passed | Failed | Ignored | Ended early |
| --- | ---: | ---: | ---: | ---: |
| `commands` | 164 | 0 | 0 | 2 |
| `freshness` | 155 | 1 | 0 | 2 |
| `history` | 41 | 0 | 0 | 0 |
| `ikarita-git` | 52 | 0 | 0 | 3 |
| Corrected single freshness test | 1 | 0 | 0 | 0 |

The five SSH signing tests ended early because git before 2.34 cannot
sign with SSH (11e). The two tests for a disk that ignores letter case
ended early, as in 1b. In the first freshness run,
`hook_failed_the_commit_passes_with_one_line` failed because git 2.31.8
could not find the `false` command after the fixture removed the folder
that contained cargo. Thus extra lines of git output broke the test's
check of the warning. Adding the system `/usr/bin/false` to the separate
PATH folder corrected the environment. The lead ran that one test again
and it passed (1 passed, 0 failed, 155 filtered out), with the expected
warning and JSON response. This completes the missing-cargo check with
both git versions. The results give 406 completed test bodies that passed
with git 2.31.8 and seven that ended early. The history group runs in the
compatibility job in CI (M3 finding 2). The speed checks belong to 1e.
