# The libraries inside

Which WhatsApp library WavePost uses, how we see that a library got old or has a security notice, and what you do when you see such a notice.

## The WhatsApp library

It is [whatsapp-rust](https://github.com/oxidezap/whatsapp-rust), under the MIT licence. Ours is based on commit
`572b55e41a36`, which is 74 commits after its release 0.9.0. On 27 December 2026 that was still the newest release.
[vendor/README.md](../vendor/README.md) always names the commit we are on.

WavePost talks to WhatsApp Web through it, without a browser. Numbers on the [official API](official-api.md) do not use it.

## What we keep in our own source

The library is 11 packages. All of them lie in `vendor/`, so a build uses that code and not a download. There are two reasons:

- **The protocol tables.** They say which names and fields WhatsApp Web uses. We make them from the files of WhatsApp Web itself with
  `scripts/protocol-tables.mjs`, so we can renew them without a release of the library. `vendor/README.md` says from which version of WhatsApp
  Web they are.
- **Our own changes.** They are small. A new group says who was not let in, a catalog can be changed, and a post in a channel is stored
  before it counts as received. [scripts/patches](../scripts/patches) holds each of them, so they come back when the tables are renewed.

One more library lies in `libraries/`: [rustls-acme](https://github.com/FlorianUekermann/rustls-acme), which gets the certificate for HTTPS.
It counted the days of a certificate with chrono, a crate that nobody maintains any more. Our copy uses the clock of Rust itself, and that
is the only change. [Its README](../libraries/rustls-acme/README.md) says when the copy can go.

Every other library comes from crates.io or npm in its published form. `Cargo.lock` and `web/pnpm-lock.yaml` hold the exact version of
each one. WavePost carries its own copy of SQLite too, which comes with the crate `libsqlite3-sys`.

## How they are checked

`node scripts/libraries.mjs` reads both lock files and asks the public registries about every version. It needs Node 22 or newer and
builds nothing. It takes a few seconds on a calm machine.

| It looks for | Where it asks | What happens |
| --- | --- | --- |
| Security notices | [OSV](https://osv.dev), which holds the notices of RustSec and those for npm | The check fails |
| Crates that nobody maintains | The same place, where RustSec marks them | The check fails |
| Versions that the author took back or marked as deprecated | crates.io and npm | It is listed |
| Libraries a major version behind | crates.io and npm | It is listed |
| A newer release of the WhatsApp library | crates.io | Both versions are listed |

The major versions are looked up for the libraries we ask for ourselves and for those the WhatsApp library asks for.

The check runs before a release: `scripts/release.sh` starts it first, beside the build from the source. When it fails, or when a registry does not answer, no release is
made. It does not run on your server, and WavePost never asks these registries by itself.

A notice can be about code that no build of ours contains. Then it goes into a short list at the top of the script, with the reason and a
date. From that date on the check fails again, so that somebody looks at it again.

What the check cannot see: a fault that nobody has reported yet, and one in C code such as SQLite when no notice names the crate around it.

## When you see a notice

Your scanner may name a library in WavePost, or you read about one.

1. Update first. [Update](install.md#update) has the steps, and fixes go into the newest version only.
2. See whether the version is still inside. Each release has a file `wavepost-<version>-parts.json` with every crate and its version, in
   the CycloneDX format that scanners read. For the code you have, run `node scripts/libraries.mjs`.
3. Look at the list at the top of [scripts/libraries.mjs](../scripts/libraries.mjs). A notice we know and accept stands there with its reason.
4. Is it still inside and not in that list? Tell us in private, as [SECURITY.md](../SECURITY.md) says. Send the number of the notice and your
   version of WavePost.

A library a major version behind is no fault by itself. Some have to wait for others: `rusqlite` 0.44 needs a newer `libsqlite3-sys` than
the WhatsApp library allows, and the dashboard stays on Solid 1 because the plugin that builds it does not take Solid 2 yet.
