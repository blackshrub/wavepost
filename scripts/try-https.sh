#!/bin/sh
# Gets certificates the way a server on the internet does, from Pebble, the test server of Let's Encrypt, in Docker.
#   scripts/try-https.sh PROGRAM
# A name and a bare address, a start again without a new order, a renewal while it runs, and a port that is closed.
set -eu
program=$(realpath "$1")
there=$(mktemp -d)
clean() {
    [ -z "${running:-}" ] || kill "$running" 2>/dev/null || true
    docker rm -f wavepost-try-https >/dev/null 2>&1 || true
    rm -rf "$there"
}
trap clean EXIT INT TERM
docker rm -f wavepost-try-https >/dev/null 2>&1 || true

# A certificate for an address lives 40 seconds here instead of six days, and is renewed after half of it.
cat >"$there/pebble.json" <<'J'
{ "pebble": {
  "listenAddress": "127.0.0.1:24000", "managementListenAddress": "127.0.0.1:24001",
  "certificate": "test/certs/localhost/cert.pem", "privateKey": "test/certs/localhost/key.pem",
  "httpPort": 24080, "tlsPort": 24443, "ocspResponderURL": "", "externalAccountBindingRequired": false,
  "profiles": {
    "default": { "description": "a name", "validityPeriod": 7776000 },
    "shortlived": { "description": "an address", "validityPeriod": 40 } } } }
J
docker create --name wavepost-try-https --network host --add-host wa.example.test:127.0.0.1 -e PEBBLE_VA_NOSLEEP=1 \
    -e PEBBLE_WFE_NONCEREJECT=0 ghcr.io/letsencrypt/pebble:latest -config /pebble.json >/dev/null
docker cp -q "$there/pebble.json" wavepost-try-https:/pebble.json
docker cp -q wavepost-try-https:/test/certs/pebble.minica.pem "$there/authority.pem"
docker start wavepost-try-https >/dev/null
until curl -s --cacert "$there/authority.pem" https://localhost:24000/dir >/dev/null; do sleep 0.2; done
curl -s --cacert "$there/authority.pem" https://localhost:24001/roots/0 >"$there/root.pem"

# begin FOLDER NAME PORT: starts the gateway.
begin() {
    env WAVEPOST_DATA="$there/$1" WAVEPOST_HTTPS="$2" WAVEPOST_HTTPS_LISTEN="[::]:$3" WAVEPOST_LISTEN=127.0.0.1:24300 \
        WAVEPOST_HTTPS_CA=https://localhost:24000/dir WAVEPOST_CA_FILE="$there/authority.pem" WAVEPOST_UPDATE_CHECK=no \
        "$program" --demo >"$there/log" 2>&1 &
    running=$!
}
end() { kill "$running"; wait "$running" 2>/dev/null || true; running=; }
# has WORDS: waits until the log says them.
has() {
    for _ in $(seq 150); do
        if grep -qF "$1" "$there/log"; then echo "ok  $1"; return; fi
        sleep 0.2
    done
    echo "It never said: $1"; cat "$there/log"; exit 1
}
ask() { curl -s --cacert "$there/root.pem" --resolve wa.example.test:24443:127.0.0.1 "$1/health"; }
serial() { echo | openssl s_client -connect 127.0.0.1:24443 2>/dev/null | openssl x509 -noout -serial; }

begin name wa.example.test 24443
has "https://wa.example.test:24443/dashboard/#start="
[ "$(ask https://wa.example.test:24443)" = OK ] && echo "ok  a browser that trusts the authority gets an answer"
[ "$(curl -s http://127.0.0.1:24300/health)" = OK ] && echo "ok  programs on this computer still use plain HTTP"
if find "$there/name/certificates" -type f -perm /077 | grep .; then echo "Others can read these files."; exit 1; fi
first=$(serial)
end
begin name wa.example.test 24443
has "https://wa.example.test:24443/dashboard/"
[ "$first" = "$(serial)" ] && echo "ok  a start again orders nothing"
end

begin address 127.0.0.1 24443
has "https://127.0.0.1:24443/dashboard/#start="
[ "$(ask https://127.0.0.1:24443)" = OK ] && echo "ok  an address without a name works too"
first=$(serial)
for _ in $(seq 60); do [ "$first" = "$(serial)" ] || break; sleep 1; done
[ "$first" != "$(serial)" ] && [ "$(ask https://127.0.0.1:24443)" = OK ] && echo "ok  it was renewed while it ran"
end

# The authority looks at port 24443, and this one listens somewhere else, as behind a firewall.
begin closed wa.example.test 24444
has "There is no certificate for https://wa.example.test:24444/dashboard/ yet"
has "http://127.0.0.1:24300/dashboard/#start="
end
echo "All of it worked."
