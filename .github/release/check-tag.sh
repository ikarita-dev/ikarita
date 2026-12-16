#!/usr/bin/env bash
# The ref is the tag v<version> of the version of the package ikarita, the
# input service is https://<host> (lower case, no port, no path), and the
# view of that version is committed (16b, steps 2 and 4). It writes the
# version to GITHUB_OUTPUT.
set -euo pipefail

version=$(cargo metadata --no-deps --format-version 1 --locked \
  | jq -r '.packages[] | select(.name == "ikarita") | .version')
if [ "$GITHUB_REF_TYPE" != tag ] || [ "$GITHUB_REF_NAME" != "v$version" ]; then
  echo "::error::the release runs on the tag v$version, not on $GITHUB_REF"
  exit 1
fi
if ! printf '%s' "$SERVICE" | grep -Eq '^https://[a-z0-9]([a-z0-9.-]*[a-z0-9])?$'; then
  echo "::error::the input service is https://<host>, with no port and no path: $SERVICE"
  exit 1
fi
cargo xtask view --check "$version"
echo "version=$version" >> "$GITHUB_OUTPUT"
