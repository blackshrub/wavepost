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
image=ghcr.io/blackshrub/wavepost
former=ghcr.io/blackshrub/wigwag    # former-name
work=$(mktemp -d)
boxes=""
trap 'for b in $boxes; do docker rm --force "$b" >/dev/null 2>&1 || true; done; rm -rf "$work"' EXIT

# Starts a demo and waits for its first answer. The words after the name of the test are the whole command.
answers() {
  what=$1 && shift
  box=$("$@")
  boxes="$boxes $box"
  for _ in $(seq 120); do
    if docker exec "$box" /wavepost health >/dev/null 2>&1 || docker logs "$box" 2>&1 | grep -q "http://"; then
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
  trivy image --quiet --scanners vuln --severity HIGH,CRITICAL --ignore-unfixed --exit-code 1 --format table wavepost-try:amd64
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
    answers "$system" docker run --detach --volume "$folder/amd64/wavepost:/wavepost:ro" --env WAVEPOST_DATA=/tmp/data \
      "$system" /wavepost --demo
  done
  # A processor without SSE4 and AVX, and an ARM one. QEMU plays both.
  printf 'FROM debian:trixie-slim\nRUN apt-get update && apt-get install -y --no-install-recommends qemu-user\n' |
    docker build --quiet --tag wavepost-emulator - >/dev/null
  answers "a processor without SSE4 and AVX" docker run --detach --volume "$folder/amd64/wavepost:/wavepost:ro" \
    --env WAVEPOST_DATA=/tmp/data wavepost-emulator qemu-x86_64 -cpu qemu64 /wavepost --demo
  arm arm64 linux/arm64 qemu-aarch64
  arm armv7 linux/arm/v7 qemu-arm
}

# The image for an ARM processor: the program answers, and its ffmpeg makes a voice note.
arm() {
  made=$(docker create --platform "$2" "wavepost-try:$1")
  boxes="$boxes $made"
  mkdir "$work/$1" && docker export "$made" | tar -x -C "$work/$1" --exclude='dev/*'
  docker run --rm --volume "$work/$1:/arm:ro" --env "PLAY=$3" wavepost-emulator sh -c '
    for file in /arm/usr/local/bin/ffmpeg /arm/usr/bin/ffmpeg; do [ ! -f $file ] || ffmpeg=$file; done
    $PLAY -L /arm $ffmpeg -v error -f lavfi -i sine=duration=1 -c:a libopus /tmp/voice.ogg && head -c 4 /tmp/voice.ogg | grep -q OggS'
  answers "the image for $1" docker run --detach --volume "$work/$1:/arm:ro" --env WAVEPOST_DATA=/tmp/data \
    wavepost-emulator "$3" -L /arm /arm/usr/local/bin/wavepost --demo
}

source() {
  mkdir "$work/source" && git archive HEAD | tar -x -C "$work/source"
  # The namespace is a new one, so the kept target folder and the registry of cargo are empty too.
  space=wavepost-$$
  docker build --quiet --no-cache --pull ${CARGO_BUILD_JOBS:+--build-arg "CARGO_BUILD_JOBS=$CARGO_BUILD_JOBS"} \
    --build-arg "BUILDKIT_CACHE_MOUNT_NS=$space" --tag wavepost-from-source "$work/source" >/dev/null
  docker buildx du --verbose | awk '/^ID:/ { id = $2 } /^Description:/ && index($0, "\"'"$space"'/") { print id }' |
    while read -r id; do docker buildx prune --force --filter "id=$id" >/dev/null; done
  answers "built from the source" docker run --detach --tmpfs /data:uid=1000 --entrypoint sh wavepost-from-source \
    -c 'exec wavepost --demo'
  docker image rm wavepost-from-source >/dev/null
}

published() {
  version=$1
  digest() { docker buildx imagetools inspect "$1" --format '{{.Manifest.Digest}}'; }
  mkdir "$work/nobody"
  for name in "$image" "$former"; do
    [ "$(digest "$name:latest")" = "$(digest "$name:$version")" ] || { echo "$name:latest is not $version" >&2; return 1; }
    # As a stranger: without a login, for each processor.
    for kind in amd64 arm64 arm/v7; do
      DOCKER_CONFIG="$work/nobody" docker pull --quiet --platform "linux/$kind" "$name:$version" >/dev/null
    done
    got=$(docker run --rm --platform linux/amd64 "$name:$version" --version)
    case "$got" in *"$version"*) ;; *) echo "$name says $got" >&2 && return 1 ;; esac
  done
  site=https://github.com/blackshrub/wavepost/releases/download/v$version
  for file in "wavepost-$version-linux-amd64.tar.gz" "wavepost-$version-linux-arm64.tar.gz" "wavepost-$version-linux-armv7.tar.gz" \
    "wavepost-$version-windows-amd64.zip" "wavepost-$version-macos-universal.zip" "wavepost-$version-parts.json" SHA256SUMS SHA256SUMS.sig; do
    curl -sfL --retry 3 --speed-limit 10000 --speed-time 20 -o "$work/$file" "$site/$file"
  done
  for file in "$work"/wavepost-*.tar.gz; do tar -C "$work" -xzf "$file"; done
  for file in "$work"/wavepost-*.zip; do unzip -q "$file" -d "$work"; done
  (cd "$work" && sha256sum --quiet --check SHA256SUMS)
  ssh-keygen -Y verify -f docs/release-signers -I wavepost -n file -s "$work/SHA256SUMS.sig" <"$work/SHA256SUMS" >/dev/null
  echo "Version $version is on the internet, whole and signed"
}

"$@"
