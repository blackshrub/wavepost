#!/bin/sh
# Builds the program people run, with link-time optimization.
#   quick    for trying a change: 30 seconds instead of minutes, but a larger program
#   measure  for benchmarks: like the real one, without link-time optimization
#   dashboard  build only the web files used by a release
set -eu
cd "$(dirname "$0")/.."
# The dashboard becomes part of the program. It is made again when something in web/ is newer than the last time.
if [ ! -s web/dist/index.html ] || [ ! -s web/dist/link.html ] || [ -n "$(find web/src web/public web/words \
    web/scripts/phrases.mjs web/*.html web/*.json web/*.yaml web/vite.config.ts -newer web/dist/index.html -print -quit)" ]; then
  pm=
  if [ "$(pnpm --version 2>/dev/null || true)" = 12.23.0 ]; then
    pm=pnpm
  elif command -v npx >/dev/null; then
    pm='npx --yes pnpm@12.23.0'
  elif [ "${1:-}" != dashboard ] && [ -s web/dist/index.html ] && [ -s web/dist/link.html ]; then
    # The Docker build gets both pages from the Node stage, with its own file times.
    echo "Using the prebuilt dashboard in web/dist. Node.js is unavailable to refresh it." >&2
  elif [ "${1:-}" = dashboard ] || [ -e web/dist/index.html ] || [ -e web/dist/link.html ]; then
    echo "The dashboard needs rebuilding. Install Node.js 22 or later with npm and run this command again." >&2
    exit 1
  else
    echo "Node.js 22 or later is not here, so this program gets no dashboard." >&2
  fi
  if [ -n "$pm" ]; then
    (cd web && $pm install --frozen-lockfile --silent && $pm run --silent build)
  fi
fi
case "${1:-}" in
  dashboard) exit 0 ;;
  quick) set -- --config 'profile.release.package.wavepost.codegen-units=128' --config 'profile.release.package.wavepost.incremental=true' ;;
  measure) set -- ;;
  *) exec cargo build --release --locked ;;
esac
exec cargo build --release --locked --config 'profile.release.lto=false' --config 'profile.release.codegen-units=16' "$@"
