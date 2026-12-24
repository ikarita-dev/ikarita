#!/usr/bin/env bash
# Publishes the crates that crates.io does not have yet, by hand, with a
# token of the owner: Trusted Publishing cannot create a crate (16b, "A new
# crate"). The workflow never runs this script. With no argument it is a
# dry run: it needs no token and publishes nothing.
#   .github/release/publish-new-crates.sh             the dry run
#   .github/release/publish-new-crates.sh --publish   publishes, forever
# It runs on the checkout of the tag v<version>, after step 7 and before the
# approval of step 8. A version that is on crates.io already is skipped, so
# it can run again, and step 8 then skips what it published.
set -euo pipefail
cd "$(dirname "$0")/../.."

# The new crates of this version, after the crate that they need at the
# same version, in the order of their dependencies. 0.1.0-alpha.26 adds
# no crate (nor did 0.1.0-alpha.24 and 0.1.0-alpha.25), so the list is empty and the job `crates` publishes all
# fifteen with Trusted Publishing. 0.1.0-alpha.23 listed "ikarita-model
# ikarita-reader-python" here, 0.1.0-alpha.21 and 0.1.0-alpha.22 had an
# empty list, 0.1.0-alpha.20 listed
# "ikarita-model ikarita-jsonc ikarita-reader-php" here,
# 0.1.0-alpha.14 to 0.1.0-alpha.19 had an empty list, 0.1.0-alpha.13
# listed "ikarita-model ikarita-reader-ruby" here, 0.1.0-alpha.6 to
# 0.1.0-alpha.12 had an empty list, and 0.1.0-alpha.5 listed
# "ikarita-model ikarita-jsonc ikarita-reader-js".
crates=""

mode=${1:-}
if [ $# -gt 1 ] || { [ -n "$mode" ] && [ "$mode" != --publish ]; }; then
  echo "usage: $0 [--publish]" >&2
  exit 2
fi
version=$(cargo metadata --no-deps --format-version 1 --locked \
  | jq -r '.packages[] | select(.name == "ikarita") | .version')

# A target folder of its own: cargo else builds the packages into target/,
# where it can reuse an old build of a package, and where the next
# `cargo test` then finds a release build of the tool (16b).
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
entry=$work/entry
missing=()
for crate in $crates; do
  status=$(curl -sS -o "$entry" -w '%{http_code}' "https://index.crates.io/${crate:0:2}/${crate:2:2}/$crate")
  case "$status" in
    200)
      if jq -e --arg v "$version" 'select(.vers == $v)' "$entry" > /dev/null; then
        echo "$crate $version is already on crates.io"
        continue
      fi
      echo "$crate is on crates.io, $version is not"
      ;;
    404) echo "$crate is new on crates.io" ;;
    *)
      echo "the sparse index answers $status for $crate" >&2
      exit 1
      ;;
  esac
  missing+=(--package "$crate")
done
if [ ${#missing[@]} -eq 0 ]; then
  echo "nothing to publish"
  exit 0
fi

if [ "$mode" != --publish ]; then
  cargo publish --dry-run --locked --target-dir "$work/target" "${missing[@]}"
  echo "dry run only: nothing was published"
  exit 0
fi
if [ "$(git rev-parse HEAD)" != "$(git rev-parse --verify --quiet "refs/tags/v$version^{commit}")" ]; then
  echo "the checkout is not the tag v$version" >&2
  exit 1
fi
if [ -z "${CARGO_REGISTRY_TOKEN:-}" ]; then
  echo "set CARGO_REGISTRY_TOKEN first (16b, \"A new crate\")" >&2
  exit 1
fi
cargo publish --locked --target-dir "$work/target" "${missing[@]}"
