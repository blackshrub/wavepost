#!/bin/sh
# Tries a release the way strangers get it. release.sh calls it, and each part also runs alone:
#   scripts/try-release.sh parts                 no part of the program has a known hole (needs trivy)
#   scripts/try-release.sh image                 nor has the finished image
#   scripts/try-release.sh programs FOLDER       the programs start on old systems and on ARM
#   scripts/try-release.sh source                a fresh copy of the code builds in Docker, without anything from before
#   scripts/try-release.sh published VERSION     what is on the internet is what was made here
#   scripts/try-release.sh renew                 writes the newest base images into the Dockerfile
set -eu
cd "$(dirname "$0")/.."
image=ghcr.io/blackshrub/wigwag
work=$(mktemp -d)
boxes=""
trap 'for b in $boxes; do docker rm --force "$b" >/dev/null 2>&1 || true; done; rm -rf "$work"' EXIT

# Starts a demo and waits for its first answer. The words after the name of the test are the whole command.
answers() {
  what=$1 && shift
  box=$("$@")
  boxes="$boxes $box"
  for _ in $(seq 120); do
    if docker exec "$box" /wigwag health >/dev/null 2>&1 || docker logs "$box" 2>&1 | grep -q "http://"; then
      echo "$what: starts and answers"
      docker rm --force "$box" >/dev/null
      return 0
    fi
    sleep 0.5
  done
  docker logs "$box" >&2 || true
  echo "$what: no answer" >&2
  return 1
}

parts() {
  # What nobody has repaired yet does not stop a release.
  trivy fs --quiet --scanners vuln --severity HIGH,CRITICAL --ignore-unfixed --exit-code 1 --format table Cargo.lock
  trivy fs --quiet --scanners vuln --severity HIGH,CRITICAL --ignore-unfixed --exit-code 1 --format table web/pnpm-lock.yaml
  echo "No part has a known hole that somebody has repaired already"
}

image() {
  trivy image --quiet --scanners vuln --severity HIGH,CRITICAL --ignore-unfixed --exit-code 1 --format table wigwag-try:amd64
  echo "Neither has the image"
}

renew() {
  # An image is named with its digest, so nobody can put another one in its place.
  sed -n 's/.*\(FROM\|--from=\)\( --platform=[^ ]*\)\{0,1\} \{0,1\}\([^ ]*\)@sha256:[0-9a-f]*.*/\3/p' Dockerfile | sort -u | while read -r name; do
    now=$(docker buildx imagetools inspect "$name" --format '{{.Manifest.Digest}}')
    sed -i "s|$name@sha256:[0-9a-f]*|$name@$now|" Dockerfile
    echo "$name $now"
  done
}

programs() {
  folder=$(cd "$1" && pwd)
  # Debian 10 has the oldest C library the program promises to work with.
  for system in debian:10-slim ubuntu:20.04; do
    answers "$system" docker run --detach --volume "$folder/amd64/wigwag:/wigwag:ro" --env WIGWAG_DATA=/tmp/data \
      "$system" /wigwag --demo
  done
  # A processor without SSE4 and AVX, and an ARM one. QEMU plays both.
  printf 'FROM debian:trixie-slim\nRUN apt-get update && apt-get install -y --no-install-recommends qemu-user\n' |
    docker build --quiet --tag wigwag-emulator - >/dev/null
  answers "a processor without SSE4 and AVX" docker run --detach --volume "$folder/amd64/wigwag:/wigwag:ro" \
    --env WIGWAG_DATA=/tmp/data wigwag-emulator qemu-x86_64 -cpu qemu64 /wigwag --demo
  arm=$(docker create --platform linux/arm64 wigwag-try:arm64)
  boxes="$boxes $arm"
  mkdir "$work/arm" && docker export "$arm" | tar -x -C "$work/arm" --exclude='dev/*'
  answers "the image for ARM" docker run --detach --volume "$work/arm:/arm:ro" --env WIGWAG_DATA=/tmp/data \
    wigwag-emulator qemu-aarch64 -L /arm /arm/usr/local/bin/wigwag --demo
}

source() {
  mkdir "$work/source" && git archive HEAD | tar -x -C "$work/source"
  # The namespace is a new one, so the kept target folder and the registry of cargo are empty too.
  space=wigwag-$$
  docker build --quiet --no-cache --pull ${CARGO_BUILD_JOBS:+--build-arg "CARGO_BUILD_JOBS=$CARGO_BUILD_JOBS"} \
    --build-arg "BUILDKIT_CACHE_MOUNT_NS=$space" --tag wigwag-from-source "$work/source" >/dev/null
  docker buildx du --verbose | awk '/^ID:/ { id = $2 } /^Description:/ && index($0, "\"'"$space"'/") { print id }' |
    while read -r id; do docker buildx prune --force --filter "id=$id" >/dev/null; done
  answers "built from the source" docker run --detach --tmpfs /data:uid=1000 --entrypoint sh wigwag-from-source \
    -c 'exec wigwag --demo'
  docker image rm wigwag-from-source >/dev/null
}

published() {
  version=$1
  digest() { docker buildx imagetools inspect "$image:$1" --format '{{.Manifest.Digest}}'; }
  [ "$(digest latest)" = "$(digest "$version")" ] || { echo "latest is not $version" >&2; return 1; }
  # As a stranger: without a login, for both processors.
  mkdir "$work/nobody"
  for kind in amd64 arm64; do
    DOCKER_CONFIG="$work/nobody" docker pull --quiet --platform "linux/$kind" "$image:$version" >/dev/null
  done
  got=$(docker run --rm --platform linux/amd64 "$image:$version" --version)
  case "$got" in *"$version"*) ;; *) echo "The image says $got" >&2 && return 1 ;; esac
  site=https://github.com/blackshrub/wigwag/releases/download/v$version
  for file in "wigwag-$version-linux-amd64.tar.gz" "wigwag-$version-linux-arm64.tar.gz" \
    "wigwag-$version-parts.json" SHA256SUMS SHA256SUMS.sig; do
    curl -sfL --retry 3 --speed-limit 10000 --speed-time 20 -o "$work/$file" "$site/$file"
  done
  (cd "$work" && sha256sum --quiet --check SHA256SUMS)
  ssh-keygen -Y verify -f docs/release-signers -I wigwag -n file -s "$work/SHA256SUMS.sig" <"$work/SHA256SUMS" >/dev/null
  echo "Version $version is on the internet, whole and signed"
}

"$@"
