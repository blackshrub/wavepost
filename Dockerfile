# The base images are named with their digest. scripts/try-release.sh renew writes the newest ones here.
# docker build -t wigwag . && docker run -p 127.0.0.1:3000:3000 -v wigwag:/data wigwag --demo
FROM node:24-slim@sha256:57701ab7c5e907b8a28c043c4ae5dad66156fc2016bc05602f07d688cf2c0202 AS web
RUN npm install --global --silent pnpm@12.23.0
WORKDIR /web
COPY web/package.json web/pnpm-lock.yaml ./
RUN pnpm install --frozen-lockfile
COPY web .
RUN pnpm run build

FROM rust:1.95-slim-trixie@sha256:e14e87345b4d5964ddcc3491d27ee046a0f23820f340c3c1e24da6880141f7c0 AS build
RUN apt-get update && apt-get install -y --no-install-recommends cmake g++ make
# "measure" is what the numbers in the README were measured with. An empty value adds link-time optimization,
# which takes several times as long: docker build --build-arg BUILD= -t wigwag .
ARG BUILD=measure
ARG CARGO_BUILD_JOBS
WORKDIR /src
COPY . .
COPY --from=web /web/dist web/dist
RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,target=/src/target \
    ./scripts/build.sh $BUILD && cp target/release/wigwag /wigwag

# The files that need a command to make them. They are the same for every kind of processor, so an image for ARM is made
# on an Intel server without imitating one.
FROM --platform=$BUILDPLATFORM debian:trixie-slim@sha256:faa19aad47c2bab02ff384beff2e98af8a452d6a089015a639b502e123d48979 AS files
RUN useradd --uid 1000 --no-create-home wigwag && install -d -m 700 /data

FROM debian:trixie-slim@sha256:faa19aad47c2bab02ff384beff2e98af8a452d6a089015a639b502e123d48979
LABEL org.opencontainers.image.source=https://github.com/blackshrub/wigwag \
      org.opencontainers.image.description="Self-hosted WhatsApp gateway that follows every message until it is read" \
      org.opencontainers.image.licenses=MIT
COPY --from=files /etc/passwd /etc/group /etc/shadow /etc/
COPY --from=files --chown=1000:1000 --chmod=700 /data /data
COPY --from=build /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/
# One file, where the package of Debian brings 180 others.
COPY --from=mwader/static-ffmpeg:8.0@sha256:415a41fa3167b890b9703d20bd0f00bf1e9dab8a4b6c27fef1445b2bf5f1ab4a /ffmpeg /usr/local/bin/
COPY --from=build /wigwag /usr/local/bin/wigwag
USER wigwag
# A hosting panel may give another PORT.
ENV WIGWAG_DATA=/data PORT=3000
VOLUME /data
EXPOSE 3000
HEALTHCHECK --interval=30s --timeout=5s --start-period=30s CMD ["wigwag", "health"]
ENTRYPOINT ["wigwag"]
