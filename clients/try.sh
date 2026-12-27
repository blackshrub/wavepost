#!/usr/bin/env bash
# Tries the clients on a practice gateway of its own: ./clients/try.sh target/release/wavepost
# Needs Node.js 22.18 or later, Python 3.10 or later, and uv, which brings mypy when it is not installed.
# Go and PHP run from here, or from their Docker image when that is on this machine. Otherwise their part is left out.
set -euo pipefail
program=$(realpath "${1:?Give the program: ./clients/try.sh target/release/wavepost}")
cd "$(dirname "$(realpath "$0")")"
work=$(mktemp -d)
port=$(node -e 'const s = require("net").createServer().listen(0, "127.0.0.1", () => { console.log(s.address().port); s.close() })')
WAVEPOST_DATA=$work/data WAVEPOST_LISTEN=127.0.0.1:$port WAVEPOST_UPDATE_CHECK=no "$program" --demo >"$work/gateway.log" 2>&1 &
gateway=$!
trap 'kill $gateway 2>/dev/null; wait $gateway 2>/dev/null; rm -rf "$work"' EXIT
export WAVEPOST_URL=http://127.0.0.1:$port PYTHONDONTWRITEBYTECODE=1
curl -s --retry 50 --retry-delay 1 --retry-connrefused "$WAVEPOST_URL/health" >/dev/null || { cat "$work/gateway.log" >&2; exit 1; }
WAVEPOST_KEY=$(cat "$work/data/api-key")
export WAVEPOST_KEY
step() { printf '\n== %s (%s s)\n' "$1" "$SECONDS"; }

step 'The generated files fit this gateway'
node make.mjs "$WAVEPOST_URL" --check

step 'Both at once: build, types, install'
typescript() { cd typescript && npm install --no-audit --no-fund --no-package-lock --loglevel=error && npm run --silent check; }
types() {
  local mypy=mypy
  command -v mypy >/dev/null || mypy='uvx mypy'
  cd python && $mypy --strict --python-version 3.10 --cache-dir "$work/mypy" wavepost test
}
install() { uv venv --quiet "$work/venv" && uv pip install --quiet --python "$work/venv" ./python; }
typescript & a=$!
(types) & b=$!
install & c=$!
wait $a; wait $b; wait $c

step 'The tests, one after the other on the same gateway'
node --test --test-reporter=dot typescript/test/client.test.ts
"$work/venv/bin/python" python/test/test_client.py

# Runs a command with Go or PHP in the folder of that client. $1 is the program, $2 its image.
left_out=
inside() {
  local name=$1 image=$2
  shift 2
  if command -v "$name" >/dev/null; then (cd "$name" && "$@")
  elif docker image inspect "$image" >/dev/null 2>&1; then
    docker run --rm --network host -e WAVEPOST_URL -e WAVEPOST_KEY -e GOCACHE=/tmp/go -v "$PWD/$name:/w:ro" -w /w "$image" "$@"
  else
    echo "LEFT OUT: there is no $name here and no image $image"
    left_out+=" $name"
  fi
}
step 'Go'
inside go golang:alpine sh -c 'test -z "$(gofmt -l .)" && go vet . && go test -count=1 .'
step 'PHP'
inside php php:8.4-fpm-alpine sh -c 'for file in $(find src test -name "*.php"); do php -l "$file" >/dev/null || exit 1; done; php test/client.php'

step 'The examples of the pages for TypeScript and Python'
mkdir "$work/examples"
(cd "$work/examples" && npm init -y >/dev/null && npm install --no-audit --no-fund --loglevel=error "$OLDPWD/typescript")
node try-examples.mjs "$work/examples" "$work/venv/bin/python"

step "${left_out:+Not tried:$left_out. }All that was tried works"
