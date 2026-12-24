#!/bin/sh
# Installs {{NAME}} on macOS or Linux with no Rust toolchain (30a): it
# downloads the binary of a release from GitHub, checks its SHA-256 against
# SHA256SUMS, puts it in ~/.local/bin and installs the skill for coding
# agents.
#
#   curl -fsSL https://{{NAME}}.dev/install.sh | sh
#
# {{NAME_UPPER}}_VERSION       the version to install (default: {{VERSION}})
# {{NAME_UPPER}}_INSTALL_DIR   the folder of the binary (default: ~/.local/bin)
# {{NAME_UPPER}}_NO_SKILL=1    do not install the skill
#
# It never uses sudo and never changes a shell profile. MIT OR Apache-2.0;
# the source is share-service/site/install.sh in
# https://github.com/{{NAME}}-dev/{{NAME}}.

set -u

NAME="{{NAME}}"
REPO="https://github.com/{{NAME}}-dev/{{NAME}}"
SITE_VERSION="{{VERSION}}"

say() { printf '%s\n' "$*"; }
note() { printf '%s install: %s\n' "$NAME" "$*" >&2; }
fail() {
  for line in "$@"; do note "$line"; done
  exit 1
}

# A path as the person sees it: the home folder is ~.
shown() {
  if [ -n "${HOME:-}" ] && [ "$HOME" != / ]; then
    case "$1" in
      "$HOME") printf '~'; return ;;
      "$HOME"/*) printf '~%s' "${1#"$HOME"}"; return ;;
    esac
  fi
  printf '%s' "$1"
}

# The way to build from source, for a system with no binary.
from_source() {
  fail "$@" "To build it from source, run (it needs Rust 1.89 or later and a C compiler):" \
    "  cargo install $NAME --locked --version $version"
}

# Sets target from the system and the CPU (uname -s, uname -m).
choose_target() {
  system=$(uname -s 2>/dev/null || true)
  cpu=$(uname -m 2>/dev/null || true)
  where="$NAME runs on macOS and Linux, on arm64 and x86-64."
  case "$system" in
    Darwin) suffix=apple-darwin ;;
    Linux) suffix=unknown-linux-musl ;;
    MINGW* | MSYS* | CYGWIN* | Windows_NT)
      from_source "There is no $NAME binary for Windows ($system $cpu)." \
        "Windows is not supported yet. $where" ;;
    *) from_source "There is no $NAME binary for $system $cpu. $where" ;;
  esac
  case "$cpu" in
    x86_64 | amd64) arch=x86_64 ;;
    arm64 | aarch64) arch=aarch64 ;;
    *) from_source "There is no $NAME binary for $system $cpu. $where" ;;
  esac
  # A shell under Rosetta on Apple silicon says x86_64.
  if [ "$suffix" = apple-darwin ] && [ "$arch" = x86_64 ] &&
    [ "$(sysctl -n sysctl.proc_translated 2>/dev/null)" = 1 ]; then
    arch=aarch64
  fi
  target="$arch-$suffix"
}

# Sets version from {{NAME_UPPER}}_VERSION, or the version of the site.
choose_version() {
  version=${{{NAME_UPPER}}_VERSION:-$SITE_VERSION}
  version=${version#v}
  case "$version" in
    "" | *[!0-9A-Za-z.+-]*) fail "{{NAME_UPPER}}_VERSION is not a version: ${{{NAME_UPPER}}_VERSION:-}" ;;
  esac
  if [ "${#version}" -gt 64 ]; then
    fail "{{NAME_UPPER}}_VERSION is not a version: it has more than 64 characters."
  fi
}

# Sets dir from {{NAME_UPPER}}_INSTALL_DIR, or ~/.local/bin.
choose_dir() {
  if [ -n "${{{NAME_UPPER}}_INSTALL_DIR:-}" ]; then
    dir=${{{NAME_UPPER}}_INSTALL_DIR%/}
  elif [ -n "${HOME:-}" ]; then
    dir="$HOME/.local/bin"
  else
    fail "HOME is not set. Set {{NAME_UPPER}}_INSTALL_DIR to the folder of the binary."
  fi
}

download() {
  if ! curl --proto '=https' --tlsv1.2 -fsSL --retry 3 -o "$2" "$1"; then
    fail "Could not download $1" \
      "Check the network. The release v$version may not exist, or may not be published yet: $REPO/releases"
  fi
}

# The SHA-256 of a file, or nothing with no tool.
sha256_of() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{ print $1 }'
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | awk '{ print $1 }'
  fi
}

# Stops, with nothing installed, when the archive is not the one of
# SHA256SUMS.
check_sum() {
  expected=$(awk -v name="$archive" '$2 == name || $2 == "*" name { print $1; exit }' "$tmp/SHA256SUMS")
  if [ -z "$expected" ]; then
    fail "SHA256SUMS of the release v$version has no line for $archive. Nothing was installed."
  fi
  actual=$(sha256_of "$tmp/$archive")
  if [ -z "$actual" ]; then
    fail "There is no sha256sum and no shasum to check the download. Nothing was installed."
  fi
  if [ "$actual" != "$expected" ]; then
    fail "The checksum of $archive is wrong. Nothing was installed." \
      "SHA256SUMS says $expected; the download is $actual."
  fi
}

# Puts the binary in the folder: a new file, checked, then renamed over
# the old one in one step.
put_binary() {
  mkdir -p "$tmp/unpack"
  if ! tar -xzf "$tmp/$archive" -C "$tmp/unpack" "$NAME" || [ ! -f "$tmp/unpack/$NAME" ]; then
    fail "$archive has no file $NAME. Nothing was installed."
  fi
  if ! mkdir -p "$dir"; then
    fail "Could not make the folder $(shown "$dir"). Set {{NAME_UPPER}}_INSTALL_DIR to another folder."
  fi
  part="$dir/.$NAME.install-$$"
  if ! cp "$tmp/unpack/$NAME" "$part" 2>/dev/null || ! chmod 755 "$part"; then
    rm -f "$part"
    fail "Could not write in $(shown "$dir"). Set {{NAME_UPPER}}_INSTALL_DIR to another folder."
  fi
  ran=$("$part" --version 2>&1)
  if [ "$ran" != "$NAME $version" ]; then
    rm -f "$part"
    fail "The binary does not run, or is not $NAME $version: $ran. Nothing was installed."
  fi
  if ! mv -f "$part" "$dir/$NAME"; then
    rm -f "$part"
    fail "Could not write $(shown "$dir")/$NAME."
  fi
}

in_path() {
  case ":${PATH:-}:" in *":$dir:"*) return 0 ;; esac
  return 1
}

# Sets profile to the file that a new terminal window of the person reads,
# or to nothing for fish, which has its own command. Terminal on macOS
# starts a login shell, and bash then reads only the first of its three
# files that is there; a terminal on Linux starts bash with no login.
choose_profile() {
  # The words of a path for the person, not a path to expand.
  # shellcheck disable=SC2088
  case "${SHELL:-}" in
    */zsh)
      profile="~/.zshrc"
      if [ -n "${ZDOTDIR:-}" ]; then profile="$(shown "${ZDOTDIR%/}")/.zshrc"; fi
      ;;
    */bash)
      profile="~/.bashrc"
      if [ "$suffix" = apple-darwin ]; then
        profile="~/.bash_profile"
        for name in .bash_profile .bash_login .profile; do
          if [ -f "${HOME:-}/$name" ]; then
            profile="~/$name"
            break
          fi
        done
      fi
      ;;
    */fish) profile="" ;;
    *) profile="~/.profile" ;;
  esac
}

# The line that puts the folder first in PATH, for the shell of the
# person.
path_advice() {
  folder=$(shown "$dir")
  case "$folder" in
    "~"/*) value="\$HOME${folder#"~"}" ;;
    *) value=$dir ;;
  esac
  choose_profile
  say "$folder is not in your PATH."
  if [ -z "$profile" ]; then
    say "Run this line once, then open a new terminal:"
    say "  fish_add_path \"$value\""
  else
    say "Add this line to $profile, then open a new terminal:"
    say "  export PATH=\"$value:\$PATH\""
  fi
}

# Another binary of the name that the shell finds first, when the folder
# is in PATH.
other_binary() {
  found=$(command -v "$NAME" 2>/dev/null || true)
  case "$found" in
    "" | "$dir/$NAME") return ;;
  esac
  note "Another $NAME comes first in your PATH: $(shown "$found")." \
    "Remove it, or put $(shown "$dir") before its folder in PATH."
}

# Installs the skill with the new binary, and says where it is. A failure
# is a warning: the binary stays.
install_skill() {
  if [ -n "${{{NAME_UPPER}}_NO_SKILL:-}" ]; then
    say "Did not install the skill ({{NAME_UPPER}}_NO_SKILL is set). Run \"$NAME skill\" to install it."
    return
  fi
  if [ -z "${HOME:-}" ]; then
    note "Did not install the skill: HOME is not set. Run \"$NAME skill --dir <folder>\" later."
    return
  fi
  if ! "$dir/$NAME" skill >"$tmp/skill.out" 2>"$tmp/skill.err"; then
    note "Warning: the skill step failed. $NAME is installed; run \"$NAME skill\" later to try again."
    sed 's/^/  /' "$tmp/skill.err" >&2
  fi
  places=""
  for place in ".claude/skills/$NAME:Claude Code" ".agents/skills/$NAME:Codex and other agents"; do
    folder="$HOME/${place%%:*}"
    if grep -qF "$NAME-version: \"$version\"" "$folder/SKILL.md" 2>/dev/null; then
      places="$places
  $(shown "$folder")/   (${place#*:})"
    fi
  done
  if [ -n "$places" ]; then
    say "Installed the $NAME skill for your coding agents:$places"
  else
    say "Did not install the skill. Run \"$NAME skill\" to see why."
  fi
}

main() {
  if ! command -v curl >/dev/null 2>&1; then
    fail "curl is not installed. Install curl, then run this again."
  fi
  choose_version
  choose_target
  choose_dir
  archive="$NAME-$version-$target.tar.gz"
  base="$REPO/releases/download/v$version"
  tmp=$(mktemp -d 2>/dev/null || mktemp -d -t "$NAME") || fail "Could not make a temporary folder."
  trap 'rm -rf "$tmp"' EXIT
  trap 'exit 130' INT
  trap 'exit 143' TERM
  download "$base/$archive" "$tmp/$archive"
  download "$base/SHA256SUMS" "$tmp/SHA256SUMS"
  check_sum
  put_binary
  say "Installed $NAME $version in $(shown "$dir")"
  if in_path; then other_binary; else path_advice; fi
  install_skill
  say "Try it: start a new session of your agent in a repository and ask:"
  say "  \"Open the $NAME map of this repository and give me a link I can copy.\""
}

main "$@"
