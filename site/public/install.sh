#!/bin/sh
# Installs or updates WavePost on Linux and macOS:
#
#   curl -fsSL https://wavepost.dev/install.sh | sh
#
# It fetches the newest release from GitHub, checks our signature on it and starts `wavepost setup`, which shows what it will
# do and asks before it changes anything. Words behind `sh -s -` go to setup:
#
#   curl -fsSL https://wavepost.dev/install.sh | sh -s - --https wa.example.com
#
# With --docker it writes a compose.yaml into ~/wavepost and starts that. It does the same by itself where only Docker can run it.
#
#   curl -fsSL https://wavepost.dev/install.sh | sh -s - --docker
#
# WAVEPOST_VERSION=1.6.0 takes that release instead of the newest one.
set -eu

FROM=https://github.com/blackshrub/wavepost/releases
SIGNER='wavepost namespaces="file" ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIKPxjNnSE5BHnybFQEHX2aI+1OJ0QC86YC4S/libQ95t'

stop() {
    echo "$1" >&2
    exit 1
}
has() { command -v "$1" >/dev/null 2>&1; }

has_docker() { has docker && docker compose version >/dev/null 2>&1; }
# The script itself comes through the input, so the answers come from the terminal.
if (: </dev/tty) 2>/dev/null; then terminal=/dev/tty; else terminal=/dev/null; fi

# Which file of a release runs here, or `docker`, or why nothing does.
kind() {
    case "$(uname -s)" in
    Darwin) echo macos-universal.zip && return ;;
    Linux) ;;
    *) echo "This script is for Linux and macOS. For Windows: https://wavepost.dev/docs/install#windows" && return ;;
    esac
    # musl has no version that programs for glibc accept, and an old glibc lacks what the program calls.
    libc=$(getconf GNU_LIBC_VERSION 2>/dev/null | cut -d' ' -f2)
    if [ -z "$libc" ] || { [ "${libc%%.*}" = 2 ] && [ "$(echo "$libc" | cut -d. -f2)" -lt 28 ]; } || [ ! -d /run/systemd/system ]; then
        if has_docker; then echo docker; else echo "This Linux runs WavePost in Docker. Install Docker, then run this line again: https://docs.docker.com/engine/install"; fi
        return
    fi
    case "$(uname -m)" in
    # A 64-bit kernel often carries a 32-bit system on a Raspberry Pi.
    x86_64 | amd64) echo linux-amd64.tar.gz ;;
    aarch64 | arm64) if [ "$(getconf LONG_BIT)" = 32 ]; then echo linux-armv7.tar.gz; else echo linux-arm64.tar.gz; fi ;;
    armv7l | armv8l) echo linux-armv7.tar.gz ;;
    *) echo "There is no program for this processor ($(uname -m)). https://wavepost.dev/docs/install says where it runs." ;;
    esac
}

newest() {
    [ -z "${WAVEPOST_VERSION:-}" ] || { echo "$WAVEPOST_VERSION" && return; }
    at=$(curl -fsSLI --retry 3 -o /dev/null -w '%{url_effective}' "$FROM/latest") || stop "GitHub does not answer. Try again in a minute."
    echo "${at##*/v}"
}

# A download that stands still for 20 seconds is begun again. The program itself shows how far it is.
fetch() {
    how=-sS
    case "$1" in *.zip | *.gz) [ ! -t 2 ] || how=--progress-bar ;; esac
    curl -fL "$how" --retry 3 --connect-timeout 20 --speed-limit 1000 --speed-time 20 -o "$there/$1" "$FROM/download/v$version/$1" ||
        stop "The download of $1 failed. Try again in a minute."
}

check() {
    # The one of Debian 10 and Red Hat 8 cannot check signatures yet, and says so.
    if has ssh-keygen && ! ssh-keygen -Y verify </dev/null 2>&1 | grep -q "unknown option"; then
        echo "$SIGNER" >"$there/signer"
        ssh-keygen -Y verify -f "$there/signer" -I wavepost -n file -s "$there/SHA256SUMS.sig" <"$there/SHA256SUMS" >/dev/null 2>&1 ||
            stop "The signature on this release is not ours. Nothing was installed."
        signed="signed by us"
    else
        signed="checksum compared. The signature needs ssh-keygen 8.1 or later, which is not here"
    fi
    want=$(awk -v file="$file" '$2 == file || $2 == "*" file { print $1 }' "$there/SHA256SUMS")
    if has sha256sum; then got=$(sha256sum "$there/$file"); else got=$(shasum -a 256 "$there/$file"); fi
    [ -n "$want" ] && [ "$want" = "${got%% *}" ] || stop "The download is damaged. Nothing was installed. Try again."
}

# Whether another program holds this port. curl ends with 7 when nobody answers there.
taken() {
    code=0
    curl -sko /dev/null --max-time 2 "https://127.0.0.1:$1/" || code=$?
    [ "$code" != 7 ]
}

# Where the dashboard opens, as `wavepost setup` asks it. Sets `https`, and leaves it empty for only this computer.
ask_where() {
    https=
    [ "$terminal" = /dev/tty ] && [ "$(uname -s)" = Linux ] && [ -z "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ] || return 0
    if taken 443; then
        echo "Port 443 belongs to another program here, so the dashboard opens through ssh, or through that program:"
        echo "https://wavepost.dev/docs/install#behind-a-proxy"
        return
    fi
    own=$(curl -fsS --max-time 5 https://1.1.1.1/cdn-cgi/trace 2>/dev/null | sed -n 's/^ip=//p') || true
    echo "Where do you want to open the dashboard?"
    echo
    echo "  1  At https://${own:-the public address of this server}, from any browser"
    echo "  2  At a name of yours, such as wa.example.com"
    echo "  3  Only from here, through ssh"
    echo
    while :; do
        printf 'Press Enter for 1, or type 2 or 3: '
        read -r choice <"$terminal" || return 0
        case "$choice" in
        "" | 1) https=yes && return ;;
        2)
            printf 'The name, which points to %s: ' "${own:-this server}"
            read -r https <"$terminal" || return 0
            [ -z "$https" ] || return 0
            ;;
        3) return ;;
        *.*) https=$choice && return ;;
        esac
    done
}

in_docker() {
    has_docker || stop "Docker is not here. Without --docker this line installs WavePost without it, or get Docker first: https://docs.docker.com/engine/install"
    docker=docker
    # Only an administrator may talk to Docker on many computers.
    docker info >/dev/null 2>&1 || docker="sudo docker"
    folder=${WAVEPOST_FOLDER:-$HOME/wavepost}
    if [ -f "$folder/compose.yaml" ]; then
        echo "Updating WavePost in $folder"
        cd "$folder" && $docker compose pull <"$terminal"
    else
        ! taken 3000 || stop "Port 3000 belongs to another program here. Without Docker WavePost takes the next free one: https://wavepost.dev/docs/install#linux"
        echo "WavePost runs in Docker here. Its compose.yaml goes into $folder."
        echo
        while [ $# -gt 0 ]; do
            case "$1" in
            --https) https=${2:?--https needs a name, such as wa.example.com, or yes} && shift ;;
            --yes) https=${https-} ;;
            *) stop "With --docker there is only --https NAME and --yes." ;;
            esac
            shift
        done
        [ -n "${https+set}" ] || ask_where
        [ -z "$https" ] && which=compose.yaml || which=compose.server.yaml
        mkdir -p "$folder" && cd "$folder"
        curl -fsSL --retry 3 -o compose.new "https://raw.githubusercontent.com/blackshrub/wavepost/v$(newest)/$which" || stop "The download failed. Try again in a minute."
        [ -z "$https" ] || echo "WAVEPOST_HTTPS=$https" >.env
        mv compose.new compose.yaml
        echo
    fi
    $docker compose up -d <"$terminal"
    echo
    if [ "$terminal" = /dev/tty ]; then
        $docker compose exec wavepost wavepost setup <"$terminal"
        # The container does not know how you came to this server.
        if [ -n "${SSH_CONNECTION:-}" ] && ! grep -qs WAVEPOST_HTTPS .env; then
            at=${SSH_CONNECTION% *} && at=${at##* }
            echo
            echo "This server is not your own computer, so run this there first, leave it open, and then open the link:"
            echo "  ssh -L 3000:127.0.0.1:3000 $(id -un)@$at"
        fi
    else
        $docker compose exec -T wavepost wavepost setup --yes </dev/null
    fi
}

main() {
    has curl || stop "This needs curl."
    if [ "${1:-}" = --docker ]; then
        shift
        in_docker "$@"
        return
    fi
    kind=$(kind)
    case "$kind" in
    docker) in_docker "$@" && return ;;
    *\ *) stop "$kind" ;;
    esac
    version=$(newest)
    file=wavepost-$version-$kind
    there=$(mktemp -d)
    trap 'rm -rf "$there"' EXIT
    trap 'exit 1' INT TERM

    echo "Fetching WavePost $version"
    fetch SHA256SUMS
    fetch SHA256SUMS.sig
    fetch "$file"
    check
    echo "  ok  $signed"
    case "$file" in
    *.zip) unzip -q "$there/$file" -d "$there" ;;
    *) tar -xzf "$there/$file" -C "$there" ;;
    esac
    program=$there/${file%.zip}
    program=${program%.tar.gz}/wavepost
    echo

    # A service for the whole computer needs its administrator. sudo forgets how you came here, and setup asks about that.
    set -- "$program" setup "$@"
    if [ "$(uname -s)" = Linux ] && [ "$(id -u)" != 0 ] && has sudo; then
        set -- sudo env "SSH_CONNECTION=${SSH_CONNECTION:-}" "DISPLAY=${DISPLAY:-}" "WAYLAND_DISPLAY=${WAYLAND_DISPLAY:-}" "$@"
    fi
    "$@" <"$terminal"
}

main "$@"
