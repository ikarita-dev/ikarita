#!/usr/bin/env bash
# The install script of the site against a published release (30a,
# "Tests", 2). The script of the source gets the version of the last GitHub
# Release of ikarita-dev/ikarita (or VERSION), and runs in a temporary HOME
# and folder: the binary must print its version, and both skills must be
# there. Then a run with a curl that changes SHA256SUMS must stop and
# install nothing. It needs the network, and gh with a token (GH_TOKEN).
set -euo pipefail

version=${VERSION:-$(gh release list --repo ikarita-dev/ikarita --exclude-drafts \
  --limit 1 --json tagName --jq '.[0].tagName')}
version=${version#v}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
sed -e 's/{{NAME_UPPER}}/IKARITA/g' -e 's/{{NAME}}/ikarita/g' \
  -e "s/{{VERSION}}/$version/g" share-service/site/install.sh > "$work/install.sh"
echo "The install script of this commit, with the release $version:"

# 1. A real install, with ~/.claude, so both skills are written.
mkdir -p "$work/home/.claude"
HOME="$work/home" IKARITA_INSTALL_DIR="$work/bin" sh "$work/install.sh" | tee "$work/out"
test "$("$work/bin/ikarita" --version)" = "ikarita $version"
grep -qF "Installed ikarita $version in $work/bin" "$work/out"
for folder in .claude .agents; do
  grep -qF "ikarita-version: \"$version\"" "$work/home/$folder/skills/ikarita/SKILL.md"
done

# 2. A curl that writes zeros in place of each sum of SHA256SUMS.
mkdir -p "$work/fake"
real=$(command -v curl)
cat > "$work/fake/curl" <<EOF
#!/bin/sh
"$real" "\$@" || exit \$?
out=
while [ \$# -gt 0 ]; do
  if [ "\$1" = -o ]; then out=\$2; fi
  shift
done
case "\$out" in
  *SHA256SUMS) sed 's/^[0-9a-f]*/0000000000000000000000000000000000000000000000000000000000000000/' "\$out" > "\$out.new" && mv "\$out.new" "\$out" ;;
esac
EOF
chmod 755 "$work/fake/curl"
if HOME="$work/home2" IKARITA_INSTALL_DIR="$work/bin2" PATH="$work/fake:$PATH" \
  sh "$work/install.sh" 2> "$work/err"; then
  echo "::error::the install script installed an archive whose checksum is wrong"
  exit 1
fi
cat "$work/err"
grep -qF "is wrong. Nothing was installed." "$work/err"
test ! -e "$work/bin2/ikarita"
echo "The install script installs the release $version and refuses a wrong checksum."
