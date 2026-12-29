#!/bin/sh
# Makes what people download, for Intel, AMD and ARM, also 32-bit ARM: the program files, and one Docker image for all of them.
#   scripts/release.sh            builds everything and tries it, publishes nothing
#   scripts/release.sh publish    then pushes the image, the commit you are on as main, and makes the release on GitHub
#   scripts/release.sh finish     only what comes after the images, when a new package was still private
# Needs cargo-zigbuild with zig, Docker and trivy, and for publishing gh and the key that signs. OUT is a folder with a few
# hundred MB of room, KEY the file with the key.
set -eu
cd "$(dirname "$0")/.."
root=$(pwd)
image=ghcr.io/blackshrub/wavepost
# Until 2.0 the image also goes out under the name it had up to 1.2, with the same tags.
former=ghcr.io/blackshrub/wigwag    # former-name
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
case $version in *-*) echo "Cargo.toml says $version. Give the release its number first." >&2; exit 1 ;; esac
out=${OUT:-$root/target/release-files}
target=${CARGO_TARGET_DIR:-$root/target}
# What scripts/release-windows.ps1 made on Windows and scripts/release-macos.sh on a Mac has to lie in the folders WINDOWS and MACOS already.
win="wavepost-$version-windows-amd64"
mac="wavepost-$version-macos-universal"
windows="${WINDOWS:-$out/windows}/$win"
macos="${MACOS:-$out/macos}/$mac"
for file in "$windows.zip" "$windows.sha256" "$macos.zip" "$macos.sha256"; do
  [ -f "$file" ] || { echo "$file is missing. Make it first, with scripts/release-windows.ps1 on Windows or scripts/release-macos.sh on a Mac." >&2; exit 1; }
done
key=${KEY:-$HOME/.config/wigwag/release-key}    # former-name
build() {
  if [ "${1:-}" = publish ]; then
    [ -z "$(git status --porcelain)" ] || { echo "Commit first, a release is made from a commit." >&2; exit 1; }
    [ -f "$key" ] || { echo "The key that signs is not at $key." >&2; exit 1; }
    # The certificates stand in the program as readable text. Other Macs refuse one that was signed without.
    unzip -p "$macos.zip" "$mac/wavepost" | grep -aq "Developer ID Certification Authority" || {
      echo "$macos.zip works only on the Mac that made it. Make it with MAC_SIGNER and MAC_NOTARY_PROFILE." >&2; exit 1; }
  fi
  # These take seconds, so they come before everything else.
  node scripts/libraries.mjs
  scripts/try-release.sh parts
  # Docker builds the commit from nothing, as somebody does who has only the code. It takes a quarter of an hour, so it runs beside
  # everything else. A rehearsal leaves it out for the commit in SOURCE_TRIED, which had it already. A release never does.
  source=""
  if [ "${1:-}" = publish ] || [ "${SOURCE_TRIED:-}" != "$(git rev-parse HEAD)" ]; then scripts/try-release.sh source & source=$!; fi
  # Real PostgreSQL, MySQL, MariaDB and S3 servers. TESTS is a test program that is there already, or one is built.
  scripts/try-servers.sh "${TESTS:-}"

  # Programs that run on every Linux since 2019: Debian 10, Ubuntu 20.04, Red Hat 8. All three at once, because the
  # last step of each takes ten to twenty minutes on a single core. Together they need about 25 GB of memory. The full link-time optimisation of Cargo.toml takes minutes longer than "thin" and makes the program 18 MB smaller.
  if [ ! -f web/dist/index.html ] || [ -n "$(find web/src web/public web/index.html web/package.json -newer web/dist/index.html)" ]; then
    (cd web && npx --yes pnpm@12.23.0 install --frozen-lockfile --silent && npx pnpm@12.23.0 run --silent build)
  fi
  make() {
    # Link-time optimization of the whole on one core took most of an hour for this one, and 13 GB. In parts it uses every core.
    [ "$2" != armv7 ] || export CARGO_PROFILE_RELEASE_LTO=thin CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
    CARGO_TARGET_DIR="$target/$2" cargo zigbuild --release --quiet --target "$1.2.28" || return 1
    mkdir -p "$out/$2/etc/ssl/certs" "$out/$2/programs" && cp "$target/$2/$1/release/wavepost" "$out/$2/wavepost"
    # What the Dockerfile takes from the stage that compiles.
    cp "$out/$2/wavepost" "$out/$2/programs/" && ln -sf wavepost "$out/$2/programs/wigwag" # former-name
    cp /etc/ssl/certs/ca-certificates.crt "$out/$2/etc/ssl/certs/"
  }
  make x86_64-unknown-linux-gnu amd64 & amd64=$!
  make aarch64-unknown-linux-gnu arm64 & arm64=$!
  make armv7-unknown-linux-gnueabihf armv7 & armv7=$!
  wait $amd64
  wait $arm64
  wait $armv7

  # The name Docker has for it.
  platform() { if [ "$1" = armv7 ]; then echo linux/arm/v7; else echo "linux/$1"; fi; }
  files=""
  for kind in amd64 arm64 armv7; do
    name="wavepost-$version-linux-$kind"
    rm -rf "${out:?}/$name" && mkdir "$out/$name" && cp "$out/$kind/wavepost" LICENSE GPL-3.0.txt README.md "$out/$name/"
    tar -C "$out" --owner=0 --group=0 --sort=name -czf "$out/$name.tar.gz" "$name"
    files="$files $name.tar.gz"
    # The folder takes the place of the stage that compiles, so the image holds the very same program.
    docker buildx build --quiet --provenance=false --platform "$(platform "$kind")" --build-context "build=$out/$kind" --load -t "wavepost-try:$kind" . >/dev/null
  done
  # Every part of others inside, with its version, in the CycloneDX format.
  trivy fs --quiet --format cyclonedx --output "$out/wavepost-$version-parts.json" Cargo.lock
  files="$files wavepost-$version-parts.json"
  # The lists from Windows and from the Mac have the sums of the zip and of the program inside.
  for file in "$windows" "$macos"; do
    other=${file##*/}
    cp "$file.zip" "$out/" && rm -rf "${out:?}/$other" && unzip -q "$out/$other.zip" -d "$out"
    (cd "$out" && tr -d '\r' <"$file.sha256" | sha256sum --check --quiet)
    files="$files $other.zip"
  done
  # FOLLOWS=1.4.0 says that nothing but following WhatsApp came after 1.4.0. Gateways from 1.4.0 on then install this release
  # by themselves. The name stands in the signed list, which older ones read past. Never for a release that changes the tables.
  rm -f "$out"/follows-whatsapp-after-*.txt
  if [ -n "${FOLLOWS:-}" ]; then
    echo "After WavePost $FOLLOWS this release only follows changes of WhatsApp." >"$out/follows-whatsapp-after-$FOLLOWS.txt"
    files="$files follows-whatsapp-after-$FOLLOWS.txt"
  fi
  # The programs inside stand in the list too: a WavePost that updated itself looks at its own at every start.
  # shellcheck disable=SC2086
  (cd "$out" && sha256sum $files wavepost-"$version"-linux-*/wavepost "$win/wavepost.exe" "$mac/wavepost" >SHA256SUMS && cat SHA256SUMS)

  # The image has to start as a stranger would start it, and answer.
  if [ "$(uname -m)" = x86_64 ]; then own=amd64; else own=arm64; fi
  box=$(docker run --detach --rm --publish 127.0.0.1::3000 "wavepost-try:$own" --demo)
  trap 'docker rm --force "$box" >/dev/null 2>&1 || true' EXIT
  at=$(docker port "$box" 3000)
  for _ in 1 2 3 4 5 6 7 8 9 10; do curl -sf -o /dev/null "http://$at/health" && break; sleep 0.5; done
  curl -sf "http://$at/health" >/dev/null && echo "The image answers on http://$at"
  docker exec "$box" sh -c 'test -s /data/api-key && ffmpeg -version | head -1'
  # A film that has to be converted, and a voice note, with nothing but what is in the image.
  docker exec "$box" sh -c 'cd /tmp && ffmpeg -v error -f lavfi -i testsrc=duration=1:size=320x240 -c:v libvpx film.webm && ffmpeg -v error -f lavfi -i sine=duration=1 sound.mp3'
  asked=$(docker exec "$box" cat /data/api-key)
  ask() { path=$1 && shift; curl -sf --max-time 60 -H "Authorization: Bearer $asked" "http://$at/v1/devices$path" "$@"; }
  ask "" --json '{"id":"trial"}' >/dev/null
  ask /trial/pair-code --json '{"phone":"6281234567890"}' >/dev/null
  for sent in video:film.webm voice:sound.mp3; do
    docker cp --quiet "$box:/tmp/${sent#*:}" "$out/${sent#*:}"
    ask "/trial/messages/${sent%:*}" -F to=6281299990001 -F "file=@$out/${sent#*:}" | grep -q '"id"' || { echo "The image cannot send ${sent#*:}" >&2; exit 1; }
    rm "$out/${sent#*:}"
    echo "The image sends ${sent#*:}"
  done
  scripts/try-release.sh image
  scripts/try-release.sh programs "$out"
  [ -z "$source" ] || wait $source

  [ "${1:-}" = publish ] || exit 0
  gh auth token | docker login ghcr.io --username blackshrub --password-stdin >/dev/null
  digest() { docker buildx imagetools inspect "$1" --format '{{.Manifest.Digest}}'; }
  for name in "$image" "$former"; do
    for kind in amd64 arm64 armv7; do
      docker tag "wavepost-try:$kind" "$name:$version-$kind" && docker push --quiet "$name:$version-$kind"
    done
    docker buildx imagetools create --tag "$name:$version" --tag "$name:latest" "$name:$version-amd64" "$name:$version-arm64" "$name:$version-armv7"
    # Who pulls without a version must get this one.
    [ "$(digest "$name:latest")" = "$(digest "$name:$version")" ] || { echo "$name:latest is not $version in the registry" >&2; exit 1; }
  done
  docker logout ghcr.io >/dev/null
}
if [ "${1:-}" != finish ]; then build "$@"; fi

# What comes after the images: main on GitHub, the signature and the release.
# A new package starts private, and then nobody but us could follow the README.
for name in "$image" "$former"; do
  path=${name#ghcr.io/}
  pass=$(curl -s "https://ghcr.io/token?scope=repository:$path:pull" | sed -n 's/.*"token":"\([^"]*\)".*/\1/p')
  curl -sf -o /dev/null -H "Authorization: Bearer $pass" -H "Accept: application/vnd.oci.image.index.v1+json" "https://ghcr.io/v2/$path/manifests/$version" || {
    echo "Strangers cannot pull $name:$version. Make the package public on GitHub, then run: scripts/release.sh finish" >&2; exit 1; }
done
git push origin HEAD:main
rm -f "$out/SHA256SUMS.sig" && ssh-keygen -q -Y sign -f "$key" -n file "$out/SHA256SUMS"
# On the page of the release a link has to be whole.
sed 's#](\.\./#](https://github.com/blackshrub/wavepost/blob/main/docs/#g' "docs/releases/$version.md" >"$out/notes.md"
# shellcheck disable=SC2046
(cd "$out" && gh release create "v$version" $(awk '$2 !~ "/" { print $2 }' SHA256SUMS) SHA256SUMS SHA256SUMS.sig --repo blackshrub/wavepost --target "$(git -C "$root" rev-parse HEAD)" \
  --title "WavePost $version" --notes-file notes.md)
scripts/try-release.sh published "$version"
echo "Now set the version in Cargo.toml to the next one with -dev, so a build from the code is not taken for this release."
