#!/usr/bin/env bash
# Tries both clients on a practice gateway of its own: ./clients/try.sh target/release/wigwag
# Needs Node.js 22.18 or later, Python 3.10 or later, and uv, which brings mypy when it is not installed.
set -euo pipefail
program=$(realpath "${1:?Give the program: ./clients/try.sh target/release/wigwag}")
cd "$(dirname "$(realpath "$0")")"
work=$(mktemp -d)
port=$(node -e 'const s = require("net").createServer().listen(0, "127.0.0.1", () => { console.log(s.address().port); s.close() })')
WIGWAG_DATA=$work/data WIGWAG_LISTEN=127.0.0.1:$port WIGWAG_UPDATE_CHECK=no "$program" --demo >"$work/gateway.log" 2>&1 &
gateway=$!
trap 'kill $gateway 2>/dev/null; wait $gateway 2>/dev/null; rm -rf "$work"' EXIT
export WIGWAG_URL=http://127.0.0.1:$port PYTHONDONTWRITEBYTECODE=1
curl -s --retry 50 --retry-delay 1 --retry-connrefused "$WIGWAG_URL/health" >/dev/null || { cat "$work/gateway.log" >&2; exit 1; }
WIGWAG_KEY=$(cat "$work/data/api-key")
export WIGWAG_KEY
step() { printf '\n== %s (%s s)\n' "$1" "$SECONDS"; }

step 'The generated files fit this gateway'
node make.mjs "$WIGWAG_URL" --check

step 'Both at once: build, types, install'
typescript() { cd typescript && npm install --no-audit --no-fund --no-package-lock --loglevel=error && npm run --silent check; }
types() {
  local mypy=mypy
  command -v mypy >/dev/null || mypy='uvx mypy'
  cd python && $mypy --strict --python-version 3.10 --cache-dir "$work/mypy" wigwag test
}
install() { uv venv --quiet "$work/venv" && uv pip install --quiet --python "$work/venv" ./python; }
typescript & a=$!
(types) & b=$!
install & c=$!
wait $a; wait $b; wait $c

step 'The tests, one after the other on the same gateway'
node --test --test-reporter=dot typescript/test/client.test.ts
"$work/venv/bin/python" python/test/test_client.py

step 'The examples of both pages'
mkdir "$work/examples"
(cd "$work/examples" && npm init -y >/dev/null && npm install --no-audit --no-fund --loglevel=error "$OLDPWD/typescript")
node try-examples.mjs "$work/examples" "$work/venv/bin/python"

step 'All of it works'
