#!/bin/sh
set -eu
umask 077
export POUR_APP_DIR="${POUR_APP_DIR:-/app}"
export POUR_BIN="${POUR_BIN:-/usr/local/bin/pour}"
export POUR_DATA_DIR="${POUR_DATA_DIR:-/data}"
export POUR_PUBLIC_ORIGIN="${POUR_PUBLIC_ORIGIN:-https://pour.sh}"
export POUR_ATELIER_ORIGIN="${POUR_ATELIER_ORIGIN:-${POUR_PUBLIC_ORIGIN%/}/nodes/atelier}"
export POUR_MONO_ORIGIN="${POUR_MONO_ORIGIN:-${POUR_PUBLIC_ORIGIN%/}/nodes/mono}"
export POUR_WEB="$POUR_APP_DIR/web"
export POUR_CAPTURE_ADAPTER="$POUR_APP_DIR/engine/capture.mjs"
export POUR_CLERK_ADAPTER="$POUR_APP_DIR/engine/clerk/verify.mjs"
export POUR_REGISTRY="${POUR_PUBLIC_ORIGIN%/}"
exec node "$POUR_APP_DIR/deploy/server.mjs"
