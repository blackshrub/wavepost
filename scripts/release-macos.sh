#!/bin/sh
# Makes the program for macOS that people download, for Apple silicon and Intel in one file: wavepost-VERSION-macos-universal.zip,
# and its checksums beside it.
#   scripts/release-macos.sh [FOLDER]
# Runs on a Mac with the command line tools of Xcode, CMake, and Rust for both processors:
#   rustup target add aarch64-apple-darwin x86_64-apple-darwin
# The dashboard has to lie in web/dist: build it in web with pnpm, or copy the folder from the machine that runs scripts/release.sh,
# which makes the other files. The last step of each processor takes about 10 GB of memory, and less with CARGO_PROFILE_RELEASE_LTO=thin.
# A file that other Macs start needs both of these:
#   MAC_SIGNER           the "Developer ID Application" certificate in the keychain, or a part of its name that no other one has
#   MAC_NOTARY_PROFILE   the name under which `xcrun notarytool store-credentials` saved the login at Apple
set -eu
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
case $version in *-*) echo "Cargo.toml says $version. Give the release its number first." >&2; exit 1 ;; esac
[ -f web/dist/index.html ] || { echo "web/dist holds no dashboard. Build it first, or the program has none." >&2; exit 1; }
signer=${MAC_SIGNER:-}
profile=${MAC_NOTARY_PROFILE:-}
case "${signer:+signer}${profile:+profile}" in signer|profile) echo "Set both MAC_SIGNER and MAC_NOTARY_PROFILE, or none." >&2; exit 1 ;; esac
target=${CARGO_TARGET_DIR:-$PWD/target}
out=${1:-$target/release-files}
mkdir -p "$out" && out=$(cd "$out" && pwd)

# macOS 27 refuses libraries that the strip tool of Rust wrote ("mis-aligned LINKEDIT string pool"), and the build loads some of
# its own. So Rust strips nothing, and Apple's tool does it at the end.
export CARGO_PROFILE_RELEASE_STRIP=none CARGO_PROFILE_RELEASE_BUILD_OVERRIDE_STRIP=none
# The oldest macOS it is made for.
export MACOSX_DEPLOYMENT_TARGET=13.0
for kind in aarch64 x86_64; do
  cargo build --release --locked --quiet --target "$kind-apple-darwin" -p wavepost --bin wavepost
  strip "$target/$kind-apple-darwin/release/wavepost"
done

name="wavepost-$version-macos-universal"
folder="$out/$name"
rm -rf "$folder" "$folder.zip" "$folder.sha256" && mkdir "$folder"
lipo -create "$target/aarch64-apple-darwin/release/wavepost" "$target/x86_64-apple-darwin/release/wavepost" -output "$folder/wavepost"
cp LICENSE GPL-3.0.txt README.md "$folder/"
# Apple wants the stricter rules of "runtime". Without a certificate they are on too, so that the try below shows whether it works with them.
if [ -n "$signer" ]; then
  codesign --force --options runtime --timestamp --sign "$signer" "$folder/wavepost"
else
  codesign --force --options runtime --sign - "$folder/wavepost"
fi
codesign --verify --strict "$folder/wavepost"

# It has to start as a stranger would start it, and answer. Only this machine can reach it, and its folder goes away again.
says=$("$folder/wavepost" --version)
[ "$says" = "wavepost $version" ] || { echo "The program says it is $says, not $version." >&2; exit 1; }
if [ -f /Library/Apple/usr/share/rosetta/rosetta ]; then
  echo "The Intel half says it is $(arch -x86_64 "$folder/wavepost" --version)"
elif [ "$(uname -m)" = arm64 ]; then
  echo "The Intel half was not started, because this Mac has no Rosetta."
fi
at=127.0.0.1:38471
rm -rf "$out/try"
WAVEPOST_LISTEN=$at WAVEPOST_DATA="$out/try" WAVEPOST_UPDATE_CHECK=no "$folder/wavepost" --demo >"$out/try.log" 2>&1 </dev/null &
run=$!
trap 'kill "$run" 2>/dev/null || true; wait "$run" 2>/dev/null || true; rm -rf "$out/try" "$out/try.log"' EXIT
answer=
for _ in $(seq 50); do
  sleep 0.2
  answer=$(curl -s -m 2 "http://$at/health") && break
done
if [ -z "$answer" ] || ! kill -0 "$run" 2>/dev/null; then
  cat "$out/try.log" >&2
  echo "The program does not answer." >&2
  exit 1
fi
echo "$says answers: $answer"

# Without the extra files that macOS adds for itself, so every system unpacks the same three.
ditto -c -k --norsrc --noextattr --noacl --keepParent "$folder" "$folder.zip"
if [ -n "$profile" ]; then
  # Apple's answer cannot be put into a program that is no app. macOS asks Apple for it at the first start.
  echo "Apple checks the file, which takes a few minutes."
  said=$(xcrun notarytool submit "$folder.zip" --keychain-profile "$profile" --wait 2>&1) || true
  case $said in *"status: Accepted"*) ;; *) echo "$said" >&2; echo "Apple did not accept it." >&2; exit 1 ;; esac
else
  echo "This file is only for this Mac. It has no signature that others trust, so do not hand it out."
  echo "For a release set MAC_SIGNER and MAC_NOTARY_PROFILE."
fi
# release.sh takes the zip only with this list, so a file that Apple refused goes nowhere.
(cd "$out" && shasum -a 256 "$name.zip" "$name/wavepost" >"$name.sha256" && cat "$name.sha256")
