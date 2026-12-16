#!/usr/bin/env bash
# The release starts only from a commit on which the workflow ci passed
# (16b, step 4): at least one run of ci.yml for a push of this commit, with
# the conclusion success. No wait: the owner runs the release again after
# the CI passed. It runs in the checkout of the tag, so HEAD is the commit
# of the tag, also for an annotated tag; an argument gives another commit.
# It needs GH_TOKEN (the permission actions: read), GITHUB_REPOSITORY and
# PUBLISHER.
set -euo pipefail

if [ "$GITHUB_REPOSITORY" != "$PUBLISHER" ]; then
  echo "::notice::the check of the CI runs only in $PUBLISHER: the branch of the check of a fork starts no CI"
  exit 0
fi
commit=${1:-$(git rev-parse HEAD)}
runs=$(gh api --method GET "repos/$GITHUB_REPOSITORY/actions/workflows/ci.yml/runs" \
  -f head_sha="$commit" -f event=push -f per_page=100 \
  --jq '[.workflow_runs[] | {status, conclusion}]')
again="Run the release again after the workflow ci passed on this commit."
if jq -e 'any(.conclusion == "success")' <<< "$runs" > /dev/null; then
  echo "the workflow ci passed on $commit"
elif jq -e 'any(.status != "completed")' <<< "$runs" > /dev/null; then
  echo "::error::the workflow ci still runs on $commit. $again"
  exit 1
elif jq -e 'length > 0' <<< "$runs" > /dev/null; then
  conclusions=$(jq -r 'map(.conclusion) | unique | join(", ")' <<< "$runs")
  echo "::error::the workflow ci did not pass on $commit ($conclusions). $again"
  exit 1
else
  echo "::error::the workflow ci has no run for a push of $commit. $again"
  exit 1
fi
