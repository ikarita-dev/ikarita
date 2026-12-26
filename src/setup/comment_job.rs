//! The CI job file of the comment (37a, 37b): `comment --on` writes it. One
//! job reads the code of the pull request and has no right to write; the
//! other one has the token that writes, and it never sees the code (D1056).

use std::path::Path;

use ikarita_model::{Map, NAME};

use super::ci_job::{go_mod_of, go_step, version_key};
use crate::comment::mark;

/// The path of the file, from the root.
#[must_use]
pub fn comment_job_path() -> String {
    format!(".github/workflows/{NAME}-comment.yml")
}

/// The first line of the file: the tool changes the line of the version only
/// in a file that starts with it.
pub(super) fn first_line() -> String {
    format!(
        "# Written by \"{NAME} comment --on\". It keeps one comment in each pull request: what changed, and the URLs to check. To turn it off, delete this file. {NAME} changes only the line {}_VERSION.",
        NAME.to_ascii_uppercase()
    )
}

/// A script as the lines of a block `run: |`.
fn block(script: &str) -> String {
    let script = script.replace("{NAME}", NAME).replace("{MARK}", &mark());
    let line = |line: &str| match line {
        "" => "\n".to_owned(),
        _ => format!("          {line}\n"),
    };
    script.lines().map(line).collect()
}

/// The text of the file for the version of the tool and the `go.mod` (from
/// the root) of the step `setup-go`, if any.
#[must_use]
pub fn comment_job_text(version: &str, go_mod: Option<&str>) -> String {
    let upper = NAME.to_ascii_uppercase();
    format!(
        "{first}
name: {NAME} comment
on:
  # Never pull_request_target: it gives the token that writes to a fork too.
  pull_request:
permissions: {{}}
concurrency:
  group: {NAME}-comment-${{{{ github.event.pull_request.number }}}}
  cancel-in-progress: true
jobs:
  # This job reads the code of the pull request. It cannot write.
  read:
    name: {NAME} reads the change
    if: github.event_name == 'pull_request'
    runs-on: ubuntu-latest
    timeout-minutes: 30
    permissions:
      contents: read
    env:
{key}{version}\"
    steps:
      - uses: actions/cache@55cc8345863c7cc4c66a329aec7e433d2d1c52a9 # v6.1.0
        id: cache
        with:
          path: ~/.cargo/bin/{NAME}
          key: {NAME}-${{{{ env.{upper}_VERSION }}}}-${{{{ runner.os }}}}-${{{{ runner.arch }}}}
      # Before the checkout: no file of the pull request is there yet.
      - name: Install {NAME}
        if: steps.cache.outputs.cache-hit != 'true'
        run: cargo install {NAME} --locked --version \"${upper}_VERSION\"
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
          fetch-depth: 2
{go}      - name: Make the text
        shell: bash
        run: |
{read}      - uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: {NAME}-comment
          path: ${{{{ runner.temp }}}}/comment
          retention-days: 1
          overwrite: true
  # This job can write a comment. It has no code of the pull request, and it
  # does not run for a fork: there the text is in the summary of the first job.
  post:
    name: {NAME} writes the comment
    needs: read
    # Also when the first job failed: an older comment must not keep old facts.
    if: ${{{{ !cancelled() && github.event_name == 'pull_request' && github.event.pull_request.head.repo.full_name == github.repository }}}}
    runs-on: ubuntu-latest
    timeout-minutes: 10
    permissions:
      pull-requests: write
    steps:
      - uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
        continue-on-error: true
        with:
          name: {NAME}-comment
          path: ${{{{ runner.temp }}}}/comment
      - name: Write the comment
        shell: bash
        env:
          GH_TOKEN: ${{{{ github.token }}}}
          NUMBER: ${{{{ github.event.pull_request.number }}}}
          HEAD: ${{{{ github.event.pull_request.head.sha }}}}
        run: |
{post}",
        first = first_line(),
        key = version_key(),
        go = go_step(go_mod),
        read = block(include_str!("comment_job/read.sh")),
        post = block(include_str!("comment_job/post.sh")),
    )
}

/// The text of the file for this repository.
#[must_use]
pub fn comment_job_of(root: &Path, version: &str, map: &Map) -> String {
    comment_job_text(version, go_mod_of(root, map).as_deref())
}
