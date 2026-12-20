#!/bin/bash
# Installs old-man-lint from the GitHub releases: macOS, Linux, and Windows through Git Bash.
# usage: install.sh [version]      e.g. install.sh v0.1.0   (default: the latest linter release)
# env:   INSTALL_DIR  where to put the binary (default /usr/local/bin, else ~/.local/bin)
set -eu

REPO="StafLoker/old-man"
BASE_URL="${OML_BASE_URL:-https://github.com/$REPO/releases}"
API_URL="${OML_API_URL:-https://api.github.com/repos/$REPO/releases?per_page=100}"

fail() {
  echo "install.sh: $1" >&2
  exit 1
}

target_of() {
  case "$(uname -s)-$(uname -m)" in
    Darwin-arm64) echo "aarch64-apple-darwin" ;;
    Darwin-x86_64) echo "x86_64-apple-darwin" ;;
    Linux-x86_64) echo "x86_64-unknown-linux-gnu" ;;
    MINGW*-x86_64 | MSYS*-x86_64 | CYGWIN*-x86_64) echo "x86_64-pc-windows-msvc" ;;
    *) fail "no release for $(uname -s) $(uname -m). Releases: $BASE_URL" ;;
  esac
}

# The linter has its own releases (tags lint-v0.1.0), apart from the plugin's, so "latest" is not enough.
latest_version() {
  local releases version
  releases=$(curl -fsSL "$API_URL") || fail "cannot reach $API_URL"
  version=$(printf '%s' "$releases" | grep -o '"tag_name": *"lint-v[^"]*"' | head -1 | sed 's/.*"lint-\(v[^"]*\)"/\1/')
  [ -n "$version" ] || fail "no old-man-lint release found. Releases: $BASE_URL"
  echo "$version"
}

sha256_of() {
  if command -v sha256sum >/dev/null; then
    sha256sum "$1" | cut -d' ' -f1
  else
    shasum -a 256 "$1" | cut -d' ' -f1
  fi
}

pick_dir() {
  local dir="${INSTALL_DIR:-/usr/local/bin}"

  if [ -z "${INSTALL_DIR:-}" ] && [ ! -w "$dir" ]; then
    dir="$HOME/.local/bin"
  fi
  mkdir -p "$dir" || fail "cannot create $dir"
  [ -w "$dir" ] || fail "cannot write to $dir. Set INSTALL_DIR to a folder you own."
  echo "$dir"
}

command -v curl >/dev/null || fail "curl is required"
command -v tar >/dev/null || fail "tar is required"

target=$(target_of)
version="${1:-$(latest_version)}"
case "$version" in v*) ;; *) version="v$version" ;; esac
tag="lint-$version"
name="oml-$version-$target"
ext=""
case "$target" in *windows*) ext=".exe" ;; esac
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

echo "Downloading $name"
curl -fsSL -o "$work/$name.tar.gz" "$BASE_URL/download/$tag/$name.tar.gz" || fail "cannot download $tag for $target"
curl -fsSL -o "$work/$name.tar.gz.sha256" "$BASE_URL/download/$tag/$name.tar.gz.sha256" || fail "cannot download the checksum of $tag"

expected=$(cut -d' ' -f1 "$work/$name.tar.gz.sha256")
actual=$(sha256_of "$work/$name.tar.gz")
[ "$expected" = "$actual" ] || fail "checksum mismatch: expected $expected, got $actual"

tar -xzf "$work/$name.tar.gz" -C "$work" || fail "cannot unpack the archive"
dir=$(pick_dir)
exe="oml$ext"
cp "$work/$name/$exe" "$dir/$exe" || fail "cannot copy the binary to $dir"
chmod +x "$dir/$exe"

echo "Installed $dir/$exe ($version)"
case ":$PATH:" in *":$dir:"*) ;; *) echo "Add $dir to your PATH to run oml." ;; esac
