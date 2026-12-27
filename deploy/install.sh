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
  case "$url" in
    http://*)
      curl -q --noproxy '*' --fail --silent --show-error --proto '=http' --connect-timeout 5 --output "$2" "$1"
      ;;
    https://*)
      curl -q --fail --silent --show-error --location --proto '=https' --proto-redir '=https' \
        --retry 2 --connect-timeout 15 --output "$2" "$1"
      ;;
  esac
}

main() {
  umask 022
  export LC_ALL=C
  for dependency in curl awk tar mktemp; do
    command -v "$dependency" >/dev/null 2>&1 || fail "Install $dependency and run the installer again."
  done
  os=$(uname -s)
  arch=$(uname -m)
  case "$os:$arch" in
    Darwin:arm64) platform=macos-arm64 ;;
    Darwin:x86_64) platform=macos-x86_64 ;;
    Linux:x86_64|Linux:amd64) platform=linux-x86_64 ;;
    Linux:aarch64|Linux:arm64) platform=linux-arm64 ;;
    *) fail "Unsupported platform: $os $arch. Use x86-64 or ARM64 macOS or Linux." ;;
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
  if [ -n "${POUR_RELEASE_URL:-}" ]; then
    url=${POUR_RELEASE_URL%/}
    case "$url" in
      https://?*) ;;
      http://127.0.0.1:*)
        case "${url#http://127.0.0.1:}" in
          ''|*[!0-9]*) fail 'Use a loopback origin with a numeric port for an HTTP release URL.' ;;
        esac
        ;;
      *) fail 'Use HTTPS or a loopback HTTP origin for POUR_RELEASE_URL.' ;;
    esac
  fi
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
  download "$url/SHA256SUMS.txt" "$stage/SHA256SUMS.txt"
  entry=$(awk -v platform="$platform" -v version="${POUR_VERSION:-}" '
    { name = $2; sub(/^\*/, "", name) }
    (version == "" && name ~ ("^pour-[A-Za-z0-9][A-Za-z0-9._-]*-" platform "\\.tar\\.gz$") ||
      version != "" && name == ("pour-" version "-" platform ".tar.gz")) &&
      length($1) == 64 && $1 !~ /[^[:xdigit:]]/ {
      print tolower($1), name
      matches++
    }
    END { if (matches != 1) exit 1 }
  ' "$stage/SHA256SUMS.txt") || fail "Expected one SHA-256 checksum for $platform in this release."
  expected=${entry%% *}
  asset=${entry#* }
  download "$url/$asset" "$stage/$asset"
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
  [ -f "$stage/payload/bin/pour" ] && [ -x "$stage/payload/bin/pour" ] || fail "Missing executable bin/pour in $asset."
  for path in web/node.html engine/capture.mjs engine/clerk/verify.mjs engine/clerk/package.json engine/clerk/package-lock.json; do
    [ -f "$stage/payload/$path" ] || fail "Missing $path in $asset."
  done
  if [ -e "$stage/payload/recipes" ]; then
    [ -f "$stage/payload/recipes/contrast-audit.js" ] && [ -f "$stage/payload/recipes/figma-tokens.js" ] \
      || fail "Missing built-in recipes in $asset."
  fi

  if [ "$os" = Darwin ] && [ -d "$stage/payload/Pour.app" ]; then
    [ -x "$stage/payload/Pour.app/Contents/Helpers/pour" ] && [ -x "$stage/payload/Pour.app/Contents/MacOS/Pour" ] \
      || fail "Missing app executable or helper in $asset."
    codesign --verify --strict --deep "$stage/payload/Pour.app" || fail "Invalid app signature in $asset."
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
