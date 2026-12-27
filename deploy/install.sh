#!/bin/sh
set -eu

fail() {
  printf 'Pour install: %s\n' "$*" >&2
  exit 1
}

replace() {
  case "$os" in
    Darwin) mv -fh "$1" "$2" ;;
    Linux) mv -fT "$1" "$2" ;;
  esac
}

download() {
  curl -q --fail --silent --show-error --location --proto '=https' --proto-redir '=https' \
    --retry 2 --connect-timeout 15 --output "$2" "$1"
}

main() {
  umask 022
  os=$(uname -s)
  arch=$(uname -m)
  case "$os:$arch" in
    Darwin:arm64) platform=macos-arm64 ;;
    Linux:x86_64|Linux:amd64) platform=linux-x86_64 ;;
    Linux:aarch64|Linux:arm64) platform=linux-arm64 ;;
    *) fail "Unsupported platform: $os $arch. Use Apple silicon macOS or x86-64 or ARM64 Linux." ;;
  esac

  releases=https://github.com/wlkr-si/pour/releases
  if [ -n "${POUR_VERSION:-}" ]; then
    case "$POUR_VERSION" in
      [!A-Za-z0-9]*|*[!A-Za-z0-9._-]*) fail 'POUR_VERSION must be a release tag.' ;;
    esac
    url="$releases/download/$POUR_VERSION"
  else
    url="$releases/latest/download"
  fi
  asset="pour-$platform.tar.gz"
  prefix="${HOME:?Set HOME before installing}/.local/pour"
  bin="$HOME/.local/bin"
  mkdir -p "$prefix/releases" "$bin"
  for link in "$prefix/current" "$bin/pour"; do
    if [ -e "$link" ] && [ ! -L "$link" ]; then
      fail "Move $link before installing."
    fi
  done

  stage=$(mktemp -d "$prefix/.install.XXXXXXXX")
  link_stage=
  trap 'rm -rf "$stage"; if [ -n "$link_stage" ]; then rm -rf "$link_stage"; fi' 0
  trap 'exit 1' HUP INT TERM
  download "$url/$asset" "$stage/$asset"
  download "$url/SHA256SUMS.txt" "$stage/SHA256SUMS.txt"
  expected=$(awk -v asset="$asset" '
    { name = $2; sub(/^\*/, "", name) }
    name == asset && length($1) == 64 && $1 !~ /[^[:xdigit:]]/ {
      print tolower($1)
      matches++
    }
    END { if (matches != 1) exit 1 }
  ' "$stage/SHA256SUMS.txt") || fail "Expected one SHA-256 checksum for $asset."
  if command -v sha256sum >/dev/null 2>&1; then
    actual=$(sha256sum "$stage/$asset")
  elif command -v shasum >/dev/null 2>&1; then
    actual=$(shasum -a 256 "$stage/$asset")
  else
    fail 'Install sha256sum or shasum and run the installer again.'
  fi
  [ "${actual%% *}" = "$expected" ] || fail "SHA-256 check failed for $asset."

  mkdir "$stage/payload"
  tar -xzf "$stage/$asset" -C "$stage/payload"
  if [ ! -x "$stage/payload/bin/pour" ] || [ ! -f "$stage/payload/web/node.html" ]; then
    fail "Invalid release layout in $asset. Expected bin/pour and web/node.html."
  fi

  release="releases/${stage##*.}"
  mv "$stage/payload" "$prefix/$release"
  ln -s "$release" "$stage/current"
  link_stage=$(mktemp -d "$bin/.pour-link.XXXXXXXX")
  ln -s "$prefix/current/bin/pour" "$link_stage/pour"
  replace "$link_stage/pour" "$bin/pour"
  replace "$stage/current" "$prefix/current"
  printf 'Installed %s\n' "$bin/pour"
  case ":${PATH:-}:" in
    *":$bin:"*) ;;
    *) printf 'Add %s to PATH to run pour by name.\n' "$bin" ;;
  esac
}

main
