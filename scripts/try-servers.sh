#!/bin/sh
# Runs the tests that need a real database or bucket: PostgreSQL 18 and 12, MySQL 8.4, MariaDB 11 and an S3 server, in Docker.
#   scripts/try-servers.sh [TEST PROGRAM]
# Without a test program it builds one. It ends with 1 when a test failed or did not run.
set -eu
cd "$(dirname "$0")/.."
servers() { docker compose -f scripts/try-servers.yml "$@"; }
clean() { servers down -v >/dev/null 2>&1 || true; }
trap clean EXIT INT TERM
clean
program=${1:-$(cargo test --lib --no-run 2>&1 | sed -n 's/.*(\(.*\))$/\1/p' | tail -1)}
servers up -d --quiet-pull --wait

failed=0
try() {
    name=$1 setting=$2 test=$3
    echo "== $name"
    told=$(env "$setting" "$program" "$test" --include-ignored --nocapture 2>&1) || failed=1
    echo "$told"
    echo "$told" | grep -q '^test result: ok. 1 passed' || failed=1
}
for port in 25418 25412; do
    at=WAVEPOST_TEST_POSTGRES=postgres://postgres:made-up@127.0.0.1:$port
    try "PostgreSQL on $port, the copy" "$at" a_real_server_holds_the_same_rows
    try "PostgreSQL on $port, keys of other gateways" "$at" keys_from_postgres_open_messages_here
done
for port in 23308 23311; do
    try "MySQL on $port, the copy" "WAVEPOST_TEST_MYSQL=mysql://root:made-up@127.0.0.1:$port" a_real_mysql_holds_the_same_rows
done
try "S3" "WAVEPOST_TEST_S3=http://shop:made-up-secret@127.0.0.1:29000/wavepost" bucket::tests::a_real_server_takes_a_file
exit $failed
