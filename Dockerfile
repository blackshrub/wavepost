# The base images are named with their digest. scripts/try-release.sh renew writes the newest ones here.
# docker build -t wavepost . && docker run -p 127.0.0.1:3000:3000 -v wavepost:/data wavepost --demo
# The dashboard is the same for every kind of processor, and there is no Node 24 for 32-bit ARM.
FROM --platform=$BUILDPLATFORM node:24-slim@sha256:57701ab7c5e907b8a28c043c4ae5dad66156fc2016bc05602f07d688cf2c0202 AS web
RUN npm install --global --silent pnpm@12.23.0
WORKDIR /web
COPY web/package.json web/pnpm-lock.yaml web/pnpm-workspace.yaml ./
RUN pnpm install --frozen-lockfile
COPY web .
RUN pnpm run build

FROM rust:1.95-slim-trixie@sha256:e14e87345b4d5964ddcc3491d27ee046a0f23820f340c3c1e24da6880141f7c0 AS build
RUN apt-get update && apt-get install -y --no-install-recommends cmake g++ make
# "measure" is what the numbers in the README were measured with. An empty value adds link-time optimization,
# which takes several times as long: docker build --build-arg BUILD= -t wavepost .
ARG BUILD=measure
ARG CARGO_BUILD_JOBS
WORKDIR /src
COPY . .
COPY --from=web /web/dist web/dist
RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,target=/src/target \
    ./scripts/build.sh $BUILD && mkdir /programs && cp target/release/wavepost /programs/ \
    && ln -s wavepost /programs/wigwag # compose files and scripts for 1.2 call it by its former-name

# The files that need a command to make them. They are the same for every kind of processor, so an image for ARM is made
# on an Intel server without imitating one.
FROM --platform=$BUILDPLATFORM debian:trixie-slim@sha256:faa19aad47c2bab02ff384beff2e98af8a452d6a089015a639b502e123d48979 AS files
RUN useradd --uid 1000 --no-create-home wavepost && install -d -m 700 /data

# ffmpeg is one file, where the package of Debian brings 180 others.
FROM mwader/static-ffmpeg:8.0@sha256:415a41fa3167b890b9703d20bd0f00bf1e9dab8a4b6c27fef1445b2bf5f1ab4a AS ffmpeg-static
FROM scratch AS ffmpeg-amd64
COPY --from=ffmpeg-static /ffmpeg /usr/local/bin/
FROM scratch AS ffmpeg-arm64
COPY --from=ffmpeg-static /ffmpeg /usr/local/bin/
# Nobody makes that file for 32-bit ARM. There it is the one of Debian, with the libraries it opens and no others.
FROM --platform=$BUILDPLATFORM debian:trixie-slim@sha256:faa19aad47c2bab02ff384beff2e98af8a452d6a089015a639b502e123d48979 AS ffmpeg-debian
RUN dpkg --add-architecture armhf && apt-get update && apt-get install -y --no-install-recommends binutils \
    && mkdir -p /debs/partial /all && apt-get install -y --no-install-recommends --download-only \
       -o Dir::Cache::archives=/debs ffmpeg:armhf \
    && rm /debs/libc6_* && for deb in /debs/*_armhf.deb; do dpkg -x "$deb" /all; done
# The C library stays the one of the image below. Some libraries lie in folders of their own, where nobody would look for them.
RUN set -eu; cd /all; to=/out/usr/lib/arm-linux-gnueabihf; mkdir -p $to /out/usr/bin; cp usr/bin/ffmpeg /out/usr/bin/; files=usr/bin/ffmpeg; \
    while [ -n "$files" ]; do more=; for file in $files; do \
      for name in $(readelf -d "$file" | sed -n 's/.*(NEEDED).*\[\(.*\)\]/\1/p'); do \
        found=$(find usr/lib -name "$name" | head -n 1); \
        [ -z "$found" ] || [ -e "$to/$name" ] || { cp -L "$found" "$to/$name"; more="$more $found"; }; \
    done; done; files=$more; done
FROM scratch AS ffmpeg-arm
COPY --from=ffmpeg-debian /out /
FROM ffmpeg-$TARGETARCH AS ffmpeg

# Two small libraries of Debian: one for programs that also run on a Linux of 2019, one for those compiled above.
FROM debian:trixie-slim@sha256:faa19aad47c2bab02ff384beff2e98af8a452d6a089015a639b502e123d48979 AS libraries

# The C library of Debian and a few commands, 2 MB in place of 30. What is not in here needs no repair either.
FROM busybox:1.37-glibc@sha256:555de78fa64c3a15fd442992286d06d568b3a7d704fb8c9bf628b435d529d2a2
COPY --from=libraries /usr/lib/*-linux-gnu*/libdl.so.2 /usr/lib/*-linux-gnu*/libgcc_s.so.1 /lib/
LABEL org.opencontainers.image.source=https://github.com/blackshrub/wavepost \
      io.modelcontextprotocol.server.name=io.github.blackshrub/wavepost \
      org.opencontainers.image.description="Self-hosted WhatsApp gateway that follows every message until it is read" \
      org.opencontainers.image.licenses=LGPL-3.0-only
COPY --from=files /etc/passwd /etc/group /etc/shadow /etc/
COPY --from=files --chown=1000:1000 --chmod=700 /data /data
COPY --from=build /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/
COPY --from=ffmpeg / /
COPY LICENSE GPL-3.0.txt /usr/share/doc/wavepost/
COPY --from=build /programs /usr/local/bin/
USER wavepost
# A hosting panel may give another PORT.
ENV PORT=3000
# The data folder is `data` in here, unless a setting names another one.
WORKDIR /
VOLUME /data
EXPOSE 3000
HEALTHCHECK --interval=30s --timeout=5s --start-period=30s CMD ["wavepost", "health"]
ENTRYPOINT ["wavepost"]
